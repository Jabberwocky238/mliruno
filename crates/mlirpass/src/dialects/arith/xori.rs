//! `arith.xori`: its fold (upstream `XOrIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, XOrI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<XOrI<'a>>> Fold<'a, O> for XOrI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Xori)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::XOrI<'a> {
    type Patterns = (XOrIXOrIConstant, (XOrIOfExtUI, (XOrIOfExtSI, (XOrINotCmpI, ()))));
}

// ---- canonicalization patterns ----

/// `XOrIXOrIConstant` (upstream's canonicalization pattern of the name)
pub struct XOrIXOrIConstant;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for XOrIXOrIConstant {
    const NAME: &'static str = "XOrIXOrIConstant";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::XOrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        Combine { inner_const_first: false, const_on_lhs: false, fold: ConstFold::Xor, merge_flags: false, new: IntBin::XOrI, const_first: false }.rewrite::<O, arith::XOrI<'a>>(rw, op)
    }
}

/// `XOrIOfExtUI` (upstream's canonicalization pattern of the name)
pub struct XOrIOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for XOrIOfExtUI {
    const NAME: &'static str = "XOrIOfExtUI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::XOrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        hoist_ext(rw, op, IntBin::XOrI, true, Nneg::Both)
    }
}

/// `XOrIOfExtSI` (upstream's canonicalization pattern of the name)
pub struct XOrIOfExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for XOrIOfExtSI {
    const NAME: &'static str = "XOrIOfExtSI";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::XOrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        hoist_ext(rw, op, IntBin::XOrI, false, Nneg::Both)
    }
}

/// `XOrINotCmpI` (upstream's canonicalization pattern of the name)
pub struct XOrINotCmpI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for XOrINotCmpI {
    const NAME: &'static str = "XOrINotCmpI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::XOrI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (l, r) = operands2(b, op);
        let Some(cmp) = def_of::<O, arith::CmpI<'a>>(b, l) else { return false };
        if !int_attr(b, r).is_some_and(|(v, t)| v.is_one() && matches!(t, Type::Integer { width: 1, .. })) {
            return false;
        }
        let Some(p) = pred_of(prop(b, cmp, "predicate").as_ref()) else { return false };
        let inverted = match p {
            EQ => NE,
            NE => EQ,
            SLT => SGE,
            SLE => SGT,
            SGT => SLE,
            SGE => SLT,
            ULT => UGE,
            ULE => UGT,
            UGT => ULE,
            _ => ULT,
        };
        let (a, c) = operands2(b, cmp);
        fuse_locs(rw, &[op, cmp]);
        {
            let (ty, rt) = (rw.ssa().value_type(a).clone(), result_ty(rw.ssa(), op));
            replace_by(rw, op, (cmpi_op(inverted), arith::CmpI::state(arith::CmpIParts { lhs: a, rhs: c, ty, result: rt }, Vec::new(), None)));
            true
        }
    }
}
