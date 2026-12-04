//! `arith.select`: its fold (upstream `SelectOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, Select};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<Select<'a>>> Fold<'a, O> for Select<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Select)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::Select<'a> {
    type Patterns = (SelectNotCond, (RedundantSelectFalse, (RedundantSelectTrue, (SelectI1ToNot, (SelectCmpIToMinMax, (SelectToExtUI, ()))))));
}

// ---- canonicalization patterns ----

/// `SelectNotCond` (upstream's canonicalization pattern of the name)
pub struct SelectNotCond;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SelectNotCond {
    const NAME: &'static str = "SelectNotCond";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::Select<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (c, t, f) = (b.operand(op, 0), b.operand(op, 1), b.operand(op, 2));
        let Some(xor) = def_of::<O, arith::XOrI<'a>>(b, c) else { return false };
        let (p, ones) = operands2(b, xor);
        if !int_attr(b, ones).is_some_and(|(v, _)| v.is_all_ones()) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.ssa().defining_op(ones));
        fuse_locs(rw, &locs);
        { { let new__ = (arith::Select { ..Default::default() }, arith::Select::state(arith::SelectParts { condition: p, true_value: f, false_value: t, condition_ty: rw.ssa().value_type(p).clone(), result: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true }
    }
}

/// `RedundantSelectFalse` (upstream's canonicalization pattern of the name)
pub struct RedundantSelectFalse;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for RedundantSelectFalse {
    const NAME: &'static str = "RedundantSelectFalse";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::Select<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (p, a, s) = (b.operand(op, 0), b.operand(op, 1), b.operand(op, 2));
        let Some(inner) = def_of::<O, arith::Select<'a>>(b, s) else { return false };
        if b.operand(inner, 0) != p {
            return false;
        }
        let c = b.operand(inner, 2);
        fuse_locs(rw, &[op, inner]);
        { { let new__ = (arith::Select { ..Default::default() }, arith::Select::state(arith::SelectParts { condition: p, true_value: a, false_value: c, condition_ty: rw.ssa().value_type(p).clone(), result: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true }
    }
}

/// `RedundantSelectTrue` (upstream's canonicalization pattern of the name)
pub struct RedundantSelectTrue;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for RedundantSelectTrue {
    const NAME: &'static str = "RedundantSelectTrue";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::Select<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (p, s, c) = (b.operand(op, 0), b.operand(op, 1), b.operand(op, 2));
        let Some(inner) = def_of::<O, arith::Select<'a>>(b, s) else { return false };
        if b.operand(inner, 0) != p {
            return false;
        }
        let a = b.operand(inner, 1);
        fuse_locs(rw, &[op, inner]);
        { { let new__ = (arith::Select { ..Default::default() }, arith::Select::state(arith::SelectParts { condition: p, true_value: a, false_value: c, condition_ty: rw.ssa().value_type(p).clone(), result: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true }
    }
}

/// `SelectI1ToNot` (upstream's canonicalization pattern of the name)
pub struct SelectI1ToNot;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SelectI1ToNot {
    const NAME: &'static str = "SelectI1ToNot";

    fn matches(op: &O) -> bool {
        Contains::<arith::Select<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (p, t, f) = (b.operand(op, 0), b.operand(op, 1), b.operand(op, 2));
        let i1 = |v: ValueId, want: bool| int_attr(b, v).is_some_and(|(x, ty)| matches!(ty, Type::Integer { width: 1, .. }) && x.is_one() == want);
        if !i1(t, false) || !i1(f, true) {
            return false;
        }
        rw.set_before(op);
        let one = constant(rw, Attribute::Bool(true), Type::I1);
        { { let new__ = (arith::XOrI { ..Default::default() }, arith::XOrI::state(arith::XOrIParts { lhs: p, rhs: one, result: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true }
    }
}

/// `SelectCmpIToMinMax` (upstream's canonicalization pattern of the name)
pub struct SelectCmpIToMinMax;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SelectCmpIToMinMax {
    const NAME: &'static str = "SelectCmpIToMinMax";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::Select<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (c, t, f) = (b.operand(op, 0), b.operand(op, 1), b.operand(op, 2));
        let Some(cmp) = def_of::<O, arith::CmpI<'a>>(b, c) else { return false };
        let (x, y) = operands2(b, cmp);
        let Some(p) = pred_of(prop(b, cmp, "predicate").as_ref()) else { return false };
        // (min, signed) of the select as the compare reads
        let (min, signed) = match p {
            SLT | SLE => (true, true),
            SGT | SGE => (false, true),
            ULT | ULE => (true, false),
            UGT | UGE => (false, false),
            _ => return false,
        };
        let min = if (t, f) == (x, y) {
            min
        } else if (t, f) == (y, x) {
            !min
        } else {
            return false;
        };
        fuse_locs(rw, &[op, cmp]);
        let ty = result_ty(rw.ssa(), op);
        match (min, signed) {
            (true, true) => replace_by(rw, op, (arith::MinSI { ..Default::default() }, arith::MinSI::state(arith::MinSIParts { lhs: x, rhs: y, result: ty }, Vec::new(), None))),
            (false, true) => replace_by(rw, op, (arith::MaxSI { ..Default::default() }, arith::MaxSI::state(arith::MaxSIParts { lhs: x, rhs: y, result: ty }, Vec::new(), None))),
            (true, false) => replace_by(rw, op, (arith::MinUI { ..Default::default() }, arith::MinUI::state(arith::MinUIParts { lhs: x, rhs: y, result: ty }, Vec::new(), None))),
            (false, false) => replace_by(rw, op, (arith::MaxUI { ..Default::default() }, arith::MaxUI::state(arith::MaxUIParts { lhs: x, rhs: y, result: ty }, Vec::new(), None))),
        };
        true
    }
}

/// `SelectToExtUI` (upstream's canonicalization pattern of the name)
pub struct SelectToExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SelectToExtUI {
    const NAME: &'static str = "SelectToExtUI";

    fn matches(op: &O) -> bool {
        Contains::<arith::Select<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let ty = b.value_type(b.result(op, 0)).clone();
        if !matches!(ty, Type::Integer { width, .. } if width != 1) {
            return false;
        }
        let (c, t, f) = (b.operand(op, 0), b.operand(op, 1), b.operand(op, 2));
        let is = |v: ValueId, one: bool| splat_int(b, v).is_some_and(|x| if one { x.is_one() } else { x.is_zero() });
        if is(t, true) && is(f, false) {
            return { { let new__ = (arith::ExtUI { ..Default::default() }, arith::ExtUI::state(arith::ExtUIParts { input: c, in_ty: rw.ssa().value_type(c).clone(), out: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true };
        }
        if is(t, false) && is(f, true) {
            let cty = b.value_type(c).clone();
            rw.set_before(op);
            let one = constant(rw, Const::int(ApInt::new(1, 1), cty.clone()).into(), cty.clone());
            let x = { rw.set_before(op); put(rw, (arith::XOrI { ..Default::default() }, arith::XOrI::state(arith::XOrIParts { lhs: c, rhs: one, result: cty }, Vec::new(), None))) };
            return { { let new__ = (arith::ExtUI { ..Default::default() }, arith::ExtUI::state(arith::ExtUIParts { input: x, in_ty: rw.ssa().value_type(x).clone(), out: result_ty(rw.ssa(), op) }, Vec::new(), None)); replace_by(rw, op, new__) }; true };
        }
        false
    }
}
