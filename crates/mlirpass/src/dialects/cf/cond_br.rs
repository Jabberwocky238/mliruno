//! `cf.cond_br`: its canonicalization patterns (upstream `CondBranchOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type};
use mlirformat::{arith, cf, ub};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: CfRegistry<'a>> Canonicalize<'a, O> for cf::CondBr<'a> {
    type Patterns = (SimplifyConstCondBranchPred, (SimplifyPassThroughCondBranch, (SimplifyCondBranchIdenticalSuccessors, (SimplifyCondBranchFromCondBranchOnSameCondition, (CondBranchTruthPropagation, (DropUnreachableCondBranch, ()))))));
}

fn tys<'a, O: mlircontext::Registry>(ssa: &mlircontext::SSA<'a, O>, vs: &[mlircontext::ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

/// A branch on a constant goes to the successor it picks
pub struct SimplifyConstCondBranchPred;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifyConstCondBranchPred {
    const NAME: &'static str = "SimplifyConstCondBranchPred";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(c) = const_int(b, b.operand(op, 0)) else { return false };
        let i = usize::from(c.is_zero());
        let (dest, operands) = (b.successors(op)[i], succ_operands(b, op, i));
        br(rw, op, dest, &operands)
    }
}

/// A successor that only branches on is passed through
pub struct SimplifyPassThroughCondBranch;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifyPassThroughCondBranch {
    const NAME: &'static str = "SimplifyPassThroughCondBranch";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (t, f) = (b.successors(op)[0], b.successors(op)[1]);
        let (to, fo) = (succ_operands(b, op, 0), succ_operands(b, op, 1));
        let (ct, cf_) = (collapse_branch(b, t, &to), collapse_branch(b, f, &fo));
        if ct.is_none() && cf_.is_none() {
            return false;
        }
        let (t, to) = ct.unwrap_or((t, to));
        let (f, fo) = cf_.unwrap_or((f, fo));
        let condition = b.operand(op, 0);
        let weights = b.get::<cf::CondBr<'a>>(op).and_then(|c| c.branch_weights.clone());
        let parts = cf::CondBrParts { condition, true_dest: t, true_types: tys(b, &to), true_dest_operands: to, false_dest: f, false_types: tys(b, &fo), false_dest_operands: fo, condition_ty: b.value_type(condition).clone() };
        rw.replace_with(op, cf::CondBr { branch_weights: weights, ..Default::default() }, cf::CondBr::state(parts, Vec::new(), None));
        true
    }
}

/// Both successors one block: a branch, its differing operands selected
pub struct SimplifyCondBranchIdenticalSuccessors;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifyCondBranchIdenticalSuccessors {
    const NAME: &'static str = "SimplifyCondBranchIdenticalSuccessors";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let dest = b.successors(op)[0];
        if dest != b.successors(op)[1] {
            return false;
        }
        let (to, fo) = (succ_operands(b, op, 0), succ_operands(b, op, 1));
        if to == fo {
            return br(rw, op, dest, &to);
        }
        if unique_predecessor(b, dest) != b.parent_block(op) {
            return false;
        }
        let cond = b.operand(op, 0);
        let cond_ty = b.value_type(cond).clone();
        rw.set_before(op);
        let mut merged = Vec::new();
        for (x, y) in to.into_iter().zip(fo) {
            if x == y {
                merged.push(x);
                continue;
            }
            let ty = rw.ssa().value_type(x).clone();
            let parts = arith::SelectParts { condition: cond, true_value: x, false_value: y, condition_ty: cond_ty.clone(), result: ty };
            merged.push(rw.put(arith::Select::default(), arith::Select::state(parts, Vec::new(), None)));
        }
        br(rw, op, dest, &merged)
    }
}

/// A branch on the condition its only predecessor branched on goes the way that one went
pub struct SimplifyCondBranchFromCondBranchOnSameCondition;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifyCondBranchFromCondBranchOnSameCondition {
    const NAME: &'static str = "SimplifyCondBranchFromCondBranchOnSameCondition";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let current = parent(b, op);
        let Some(pred) = single_predecessor(b, current) else { return false };
        let Some(pb) = b.last_op(pred).filter(|t| b.is::<cf::CondBr<'a>>(*t)) else { return false };
        if b.operand(pb, 0) != b.operand(op, 0) {
            return false;
        }
        let i = usize::from(b.successors(pb)[0] != current);
        let (dest, operands) = (b.successors(op)[i], succ_operands(b, op, i));
        br(rw, op, dest, &operands)
    }
}

/// In a successor only it reaches, the condition is the constant that took there
pub struct CondBranchTruthPropagation;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for CondBranchTruthPropagation {
    const NAME: &'static str = "CondBranchTruthPropagation";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let mut replaced = false;
        let cond = rw.ssa().operand(op, 0);
        for (i, value) in [(0, true), (1, false)] {
            let dest = rw.ssa().successors(op)[i];
            if single_predecessor(rw.ssa(), dest).is_none() {
                continue;
            }
            let mut constant = None;
            let uses = rw.ssa().uses(cond).to_vec();
            for u in uses.into_iter().rev() {
                if rw.ssa().parent_block(u.op) != Some(dest) {
                    continue;
                }
                replaced = true;
                let c = match constant {
                    Some(c) => c,
                    None => {
                        rw.set_before(op);
                        let parts = arith::ConstantParts { result: Type::I1 };
                        let v = rw.put(arith::Constant { value: Attribute::Bool(value) }, arith::Constant::state(parts, Vec::new(), None));
                        constant = Some(v);
                        v
                    }
                };
                rw.set_operand(u.op, u.index as usize, c);
            }
        }
        replaced
    }
}

/// A successor that is only `ub.unreachable` is not taken
pub struct DropUnreachableCondBranch;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for DropUnreachableCondBranch {
    const NAME: &'static str = "DropUnreachableCondBranch";

    fn matches(op: &O) -> bool {
        Contains::<cf::CondBr<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (t, f) = (b.successors(op)[0], b.successors(op)[1]);
        let unreachable = |blk| b.block_len(blk) == 1 && b.last_op(blk).is_some_and(|o| b.is::<ub::UnreachableOp<'a>>(o));
        if unreachable(t) {
            let operands = succ_operands(b, op, 1);
            return br(rw, op, f, &operands);
        }
        if unreachable(f) {
            let operands = succ_operands(b, op, 0);
            return br(rw, op, t, &operands);
        }
        false
    }
}
