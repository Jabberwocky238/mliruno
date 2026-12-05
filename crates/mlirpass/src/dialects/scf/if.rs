//! `scf.if`: its fold and canonicalization patterns (upstream `SCF.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type, SSA};
use mlirformat::{arith, scf};

use super::_canonicalize::*;
use crate::region_branch::{InlineRegionBranchOp, MakeRegionBranchOpSuccessorInputsDead, RemoveDeadRegionBranchOpSuccessorInputs, RemoveDuplicateSuccessorInputUses};
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ScfRegistry<'a>> Fold<'a, O> for scf::If<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_if(ssa, op, c)
    }
}

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::If<'a> {
    type Patterns = (CombineIfs, (CombineNestedIfs, (ConditionPropagation, (ConvertTrivialIfToSelect, (RemoveEmptyElseBranch, (ReplaceIfYieldWithConditionOrValue, (MakeRegionBranchOpSuccessorInputsDead<scf::If<'a>>, (RemoveDuplicateSuccessorInputUses<scf::If<'a>>, (RemoveDeadRegionBranchOpSuccessorInputs<scf::If<'a>>, (InlineRegionBranchOp<scf::If<'a>>, ()))))))))));
}

// TODO: RegionBranchOpInterfacePatterns and InlineRegionBranchOp need RegionBranchOpInterface, not in
// mlirformat yet

/// `ConvertTrivialIfToSelect` (upstream's canonicalization pattern of the name)
pub struct ConvertTrivialIfToSelect;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ConvertTrivialIfToSelect {
    const NAME: &'static str = "ConvertTrivialIfToSelect";

    fn matches(op: &O) -> bool {
        Contains::<scf::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.results(op).is_empty() {
            return false;
        }
        let cond = b.operand(op, 0);
        let (tr, er) = (b.region(op, 0), b.region(op, 1));
        let (Some(ty), Some(ey)) = (region_terminator(b, op, 0), region_terminator(b, op, 1)) else { return false };
        let (targs, eargs) = (b.operands(ty).to_vec(), b.operands(ey).to_vec());
        let non_hoistable: Vec<Type<'a>> = targs.iter().zip(&eargs).filter(|(t, e)| value_region(b, **t) == Some(tr) || value_region(b, **e) == Some(er)).map(|(t, _)| b.value_type(*t).clone()).collect();
        if non_hoistable.len() == b.results(op).len() {
            return false;
        }
        let loc = b.loc(op).cloned();
        rw.set_before(op);
        let new = new_if(rw, cond, non_hoistable, tr, loc);
        let (nt, ne) = (rw.ssa().region(new, 0), rw.ssa().region(new, 1));
        rw.inline_region(tr, nt, 0);
        rw.inline_region(er, ne, 0);
        let mut results = Vec::new();
        let (mut ty_vals, mut fy_vals) = (Vec::new(), Vec::new());
        rw.set_before(new);
        for (t, e) in targs.into_iter().zip(eargs) {
            let s = rw.ssa();
            if value_region(s, t) == Some(nt) || value_region(s, e) == Some(ne) {
                results.push(s.result(new, ty_vals.len()));
                ty_vals.push(t);
                fy_vals.push(e);
            } else if t == e {
                results.push(t);
            } else {
                let parts = arith::SelectParts { condition: cond, true_value: t, false_value: e, condition_ty: s.value_type(cond).clone(), result: s.value_type(t).clone() };
                results.push(rw.put(arith::Select::default(), arith::Select::state(parts, Vec::new(), None)));
            }
        }
        let (Some(old_ty), Some(old_ey)) = (region_terminator(rw.ssa(), new, 0), region_terminator(rw.ssa(), new, 1)) else { return false };
        replace_yield(rw, old_ty, &ty_vals);
        replace_yield(rw, old_ey, &fy_vals);
        rw.replace_op(op, &results);
        true
    }
}

/// `ConditionPropagation` (upstream's canonicalization pattern of the name)
pub struct ConditionPropagation;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ConditionPropagation {
    const NAME: &'static str = "ConditionPropagation";

    fn matches(op: &O) -> bool {
        Contains::<scf::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let cond = b.operand(op, 0);
        if constant_of(b, cond).is_some() {
            return false;
        }
        let (tr, er) = (b.region(op, 0), b.region(op, 1));
        let mut changed = false;
        let (mut t_const, mut f_const) = (None, None);
        for u in rw.ssa().uses(cond).to_vec().into_iter().rev() {
            let Some(r) = op_region(rw.ssa(), u.op) else { continue };
            let side = if region_encloses(rw.ssa(), tr, r) {
                true
            } else if region_encloses(rw.ssa(), er, r) {
                false
            } else {
                continue;
            };
            changed = true;
            let slot = if side { &mut t_const } else { &mut f_const };
            let c = match *slot {
                Some(c) => c,
                None => {
                    rw.set_before(op);
                    let c = arith_constant(rw, Attribute::Bool(side), Type::I1);
                    *slot = Some(c);
                    c
                }
            };
            rw.set_operand(u.op, u.index as usize, c);
        }
        changed
    }
}

/// `ReplaceIfYieldWithConditionOrValue` (upstream's canonicalization pattern of the name)
pub struct ReplaceIfYieldWithConditionOrValue;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ReplaceIfYieldWithConditionOrValue {
    const NAME: &'static str = "ReplaceIfYieldWithConditionOrValue";

    fn matches(op: &O) -> bool {
        Contains::<scf::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.results(op).is_empty() {
            return false;
        }
        let (Some(ty), Some(ey)) = (region_terminator(b, op, 0), region_terminator(b, op, 1)) else { return false };
        let triples: Vec<_> = b.operands(ty).iter().zip(b.operands(ey)).zip(b.results(op)).map(|((t, e), r)| (*t, *e, *r)).collect();
        let cond = b.operand(op, 0);
        rw.set_before(op);
        let mut changed = false;
        for (t, e, r) in triples {
            if t == e {
                if rw.ssa().has_uses(r) {
                    rw.replace_all_uses(r, t);
                    changed = true;
                }
                continue;
            }
            let (Some(Attribute::Bool(tv)), Some(Attribute::Bool(fv))) = (constant_of(rw.ssa(), t), constant_of(rw.ssa(), e)) else { continue };
            if !tv && fv && rw.ssa().has_uses(r) {
                let one = arith_constant(rw, Attribute::Bool(true), Type::I1);
                let parts = arith::XOrIParts { lhs: cond, rhs: one, result: Type::I1 };
                let x = rw.put(arith::XOrI::default(), arith::XOrI::state(parts, Vec::new(), None));
                rw.replace_all_uses(r, x);
                changed = true;
            }
            if tv && !fv && rw.ssa().has_uses(r) {
                rw.replace_all_uses(r, cond);
                changed = true;
            }
        }
        changed
    }
}

/// `CombineIfs` (upstream's canonicalization pattern of the name)
pub struct CombineIfs;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for CombineIfs {
    const NAME: &'static str = "CombineIfs";

    fn matches(op: &O) -> bool {
        Contains::<scf::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        combine_ifs(rw, op)
    }
}

/// `RemoveEmptyElseBranch` (upstream's canonicalization pattern of the name)
pub struct RemoveEmptyElseBranch;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for RemoveEmptyElseBranch {
    const NAME: &'static str = "RemoveEmptyElseBranch";

    fn matches(op: &O) -> bool {
        Contains::<scf::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !b.results(op).is_empty() {
            return false;
        }
        let Some(eb) = entry(b, op, 1) else { return false };
        if b.block_len(eb) != 1 {
            return false;
        }
        let (tr, cond, loc) = (b.region(op, 0), b.operand(op, 0), b.loc(op).cloned());
        rw.set_before(op);
        let new = new_if(rw, cond, Vec::new(), tr, loc);
        let nt = rw.ssa().region(new, 0);
        rw.inline_region(tr, nt, 0);
        rw.erase_op(op);
        true
    }
}

/// `CombineNestedIfs` (upstream's canonicalization pattern of the name)
pub struct CombineNestedIfs;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for CombineNestedIfs {
    const NAME: &'static str = "CombineNestedIfs";

    fn matches(op: &O) -> bool {
        Contains::<scf::If<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        combine_nested_ifs(rw, op)
    }
}
