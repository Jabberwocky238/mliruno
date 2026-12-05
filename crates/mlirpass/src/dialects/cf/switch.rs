//! `cf.switch`: its canonicalization patterns (upstream `SwitchOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::cf;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: CfRegistry<'a>> Canonicalize<'a, O> for cf::Switch<'a> {
    type Patterns = (SimplifySwitchWithOnlyDefault, (DropSwitchCasesThatMatchDefault, (SimplifyConstSwitchValue, (SimplifyPassThroughSwitch, (SimplifySwitchFromSwitchOnSameCondition, (SimplifySwitchFromDefaultSwitchOnSameCondition, ()))))));
}

/// A switch of only its default a branch
pub struct SimplifySwitchWithOnlyDefault;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifySwitchWithOnlyDefault {
    const NAME: &'static str = "SimplifySwitchWithOnlyDefault";

    fn matches(op: &O) -> bool {
        Contains::<cf::Switch<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.successors(op).len() != 1 {
            return false;
        }
        let (dest, operands) = (b.successors(op)[0], succ_operands(b, op, 0));
        br(rw, op, dest, &operands)
    }
}

/// Cases that go where the default goes, with its operands, go
pub struct DropSwitchCasesThatMatchDefault;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for DropSwitchCasesThatMatchDefault {
    const NAME: &'static str = "DropSwitchCasesThatMatchDefault";

    fn matches(op: &O) -> bool {
        Contains::<cf::Switch<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(values) = case_values(b, op) else { return false };
        let default = (b.successors(op)[0], succ_operands(b, op, 0));
        let mut cases = Vec::new();
        let mut changed = false;
        for (i, v) in values.into_iter().enumerate() {
            let (d, o) = (b.successors(op)[i + 1], succ_operands(b, op, i + 1));
            if d == default.0 && o == default.1 {
                changed = true;
                continue;
            }
            cases.push((v, d, o));
        }
        if !changed {
            return false;
        }
        let flag = b.operand(op, 0);
        switch(rw, op, flag, default, cases)
    }
}

/// A switch on a constant a branch to the case it picks
pub struct SimplifyConstSwitchValue;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifyConstSwitchValue {
    const NAME: &'static str = "SimplifyConstSwitchValue";

    fn matches(op: &O) -> bool {
        Contains::<cf::Switch<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(v) = const_int(b, b.operand(op, 0)) else { return false };
        let i = case_values(b, op).and_then(|vals| vals.iter().position(|x| *x == v)).map_or(0, |k| k + 1);
        let (dest, operands) = (b.successors(op)[i], succ_operands(b, op, i));
        br(rw, op, dest, &operands)
    }
}

/// Destinations that only branch on are passed through
pub struct SimplifyPassThroughSwitch;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifyPassThroughSwitch {
    const NAME: &'static str = "SimplifyPassThroughSwitch";

    fn matches(op: &O) -> bool {
        Contains::<cf::Switch<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(values) = case_values(b, op) else { return false };
        let mut changed = false;
        let mut cases = Vec::new();
        for (i, v) in values.into_iter().enumerate() {
            let (d, o) = (b.successors(op)[i + 1], succ_operands(b, op, i + 1));
            let (d, o) = match collapse_branch(b, d, &o) {
                Some(c) => {
                    changed = true;
                    c
                }
                None => (d, o),
            };
            cases.push((v, d, o));
        }
        let (d, o) = (b.successors(op)[0], succ_operands(b, op, 0));
        let default = match collapse_branch(b, d, &o) {
            Some(c) => {
                changed = true;
                c
            }
            None => (d, o),
        };
        if !changed {
            return false;
        }
        let flag = b.operand(op, 0);
        switch(rw, op, flag, default, cases)
    }
}

/// A switch reached by a case of a switch on its flag a branch to the destination of that case
pub struct SimplifySwitchFromSwitchOnSameCondition;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifySwitchFromSwitchOnSameCondition {
    const NAME: &'static str = "SimplifySwitchFromSwitchOnSameCondition";

    fn matches(op: &O) -> bool {
        Contains::<cf::Switch<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let current = parent(b, op);
        let Some(pred) = single_predecessor(b, current) else { return false };
        let Some(ps) = b.last_op(pred).filter(|t| b.is::<cf::Switch<'a>>(*t)) else { return false };
        if b.operand(ps, 0) != b.operand(op, 0) || b.successors(ps)[0] == current {
            return false;
        }
        let i = match b.successors(ps)[1..].iter().position(|d| *d == current) {
            Some(k) => {
                let value = case_values(b, ps).and_then(|v| v.get(k).copied());
                value.and_then(|v| case_values(b, op).and_then(|vals| vals.iter().position(|x| *x == v))).map_or(0, |j| j + 1)
            }
            None => 0,
        };
        let (dest, operands) = (b.successors(op)[i], succ_operands(b, op, i));
        br(rw, op, dest, &operands)
    }
}

/// A switch reached by the default of a switch on its flag drops the cases that one took elsewhere
pub struct SimplifySwitchFromDefaultSwitchOnSameCondition;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for SimplifySwitchFromDefaultSwitchOnSameCondition {
    const NAME: &'static str = "SimplifySwitchFromDefaultSwitchOnSameCondition";

    fn matches(op: &O) -> bool {
        Contains::<cf::Switch<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let current = parent(b, op);
        let Some(pred) = single_predecessor(b, current) else { return false };
        let Some(ps) = b.last_op(pred).filter(|t| b.is::<cf::Switch<'a>>(*t)) else { return false };
        if b.operand(ps, 0) != b.operand(op, 0) || b.successors(ps)[0] != current {
            return false;
        }
        let pred_values = case_values(b, ps).unwrap_or_default();
        let remove: Vec<_> = pred_values.iter().enumerate().filter(|(i, _)| b.successors(ps)[i + 1] != current).map(|(_, v)| *v).collect();
        let Some(values) = case_values(b, op) else { return false };
        let mut changed = false;
        let mut cases = Vec::new();
        for (i, v) in values.into_iter().enumerate() {
            if remove.contains(&v) {
                changed = true;
                continue;
            }
            cases.push((v, b.successors(op)[i + 1], succ_operands(b, op, i + 1)));
        }
        if !changed {
            return false;
        }
        let default = (b.successors(op)[0], succ_operands(b, op, 0));
        let flag = b.operand(op, 0);
        switch(rw, op, flag, default, cases)
    }
}
