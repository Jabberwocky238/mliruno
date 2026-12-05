//! `scf.while`: its canonicalization patterns (upstream `SCF.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type};
use mlirformat::{arith, scf};

use super::_canonicalize::*;
use crate::region_branch::{InlineRegionBranchOp, MakeRegionBranchOpSuccessorInputsDead, RemoveDeadRegionBranchOpSuccessorInputs, RemoveDuplicateSuccessorInputUses};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::While<'a> {
    type Patterns = (WhileConditionTruth, (WhileCmpCond, (WhileOpAlignBeforeArgs, (WhileMoveIfDown, (MakeRegionBranchOpSuccessorInputsDead<scf::While<'a>>, (RemoveDuplicateSuccessorInputUses<scf::While<'a>>, (RemoveDeadRegionBranchOpSuccessorInputs<scf::While<'a>>, (InlineRegionBranchOp<scf::While<'a>>, ()))))))));
}

// TODO: RegionBranchOpInterfacePatterns and InlineRegionBranchOp need RegionBranchOpInterface, not in
// mlirformat yet

/// `WhileConditionTruth` (upstream's canonicalization pattern of the name)
pub struct WhileConditionTruth;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for WhileConditionTruth {
    const NAME: &'static str = "WhileConditionTruth";

    fn matches(op: &O) -> bool {
        Contains::<scf::While<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (Some(term), Some(after)) = (region_terminator(b, op, 0), entry(b, op, 1)) else { return false };
        let cond = b.operand(term, 0);
        let pairs: Vec<_> = b.operands(term)[1..].iter().zip(b.args(after)).map(|(a, x)| (*a, *x)).collect();
        let mut constant = None;
        let mut replaced = false;
        for (yielded, arg) in pairs {
            if yielded == cond && rw.ssa().has_uses(arg) {
                let c = match constant {
                    Some(c) => c,
                    None => {
                        rw.set_before(op);
                        let ty = rw.ssa().value_type(cond).clone();
                        let c = arith_constant(rw, Attribute::Bool(true), ty);
                        constant = Some(c);
                        c
                    }
                };
                rw.replace_all_uses(arg, c);
                replaced = true;
            }
        }
        replaced
    }
}

/// `WhileCmpCond` (upstream's canonicalization pattern of the name)
pub struct WhileCmpCond;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for WhileCmpCond {
    const NAME: &'static str = "WhileCmpCond";

    fn matches(op: &O) -> bool {
        Contains::<scf::While<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (Some(term), Some(after)) = (region_terminator(b, op, 0), entry(b, op, 1)) else { return false };
        let Some(cmp) = def_of::<O, arith::CmpI<'a>>(b, b.operand(term, 0)) else { return false };
        let pairs: Vec<_> = b.operands(term)[1..].iter().zip(b.args(after)).map(|(a, x)| (*a, *x)).collect();
        let pred = int_of(prop(b, cmp, "predicate").as_ref());
        let mut changed = false;
        for (yielded, arg) in pairs {
            for idx in 0..2 {
                if yielded != rw.ssa().operand(cmp, idx) {
                    continue;
                }
                for u in rw.ssa().uses(arg).to_vec().into_iter().rev() {
                    let cmp2 = u.op;
                    let s = rw.ssa();
                    if !s.is::<arith::CmpI<'a>>(cmp2) || s.parent_block(cmp2).is_none() {
                        continue;
                    }
                    if s.operand(cmp2, 1 - idx) != s.operand(cmp, 1 - idx) {
                        continue;
                    }
                    let p2 = int_of(prop(s, cmp2, "predicate").as_ref());
                    let same = if pred == p2 {
                        true
                    } else if p2.zip(pred).is_some_and(|(x, y)| x == invert(y)) {
                        false
                    } else {
                        continue;
                    };
                    let state = arith::Constant::state(arith::ConstantParts { result: Type::I1 }, Vec::new(), None);
                    rw.replace_with(cmp2, arith::Constant { value: Attribute::Bool(same) }, state);
                    changed = true;
                }
            }
        }
        changed
    }
}

/// `WhileOpAlignBeforeArgs` (upstream's canonicalization pattern of the name)
pub struct WhileOpAlignBeforeArgs;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for WhileOpAlignBeforeArgs {
    const NAME: &'static str = "WhileOpAlignBeforeArgs";

    fn matches(op: &O) -> bool {
        Contains::<scf::While<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        align_before_args(rw, op)
    }
}

/// `WhileMoveIfDown` (upstream's canonicalization pattern of the name)
pub struct WhileMoveIfDown;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for WhileMoveIfDown {
    const NAME: &'static str = "WhileMoveIfDown";

    fn matches(op: &O) -> bool {
        Contains::<scf::While<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        while_move_if_down(rw, op)
    }
}
