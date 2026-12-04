//! `arith.trunci`: its fold (upstream `TruncIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, TruncI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<TruncI<'a>>> Fold<'a, O> for TruncI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Trunci)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::TruncI<'a> {
    type Patterns = (TruncIExtSIToExtSI, (TruncIExtUIToExtUI, (TruncIShrSIToTrunciShrUI, ())));
}

// ---- canonicalization patterns ----

/// `TruncIExtSIToExtSI` (upstream's canonicalization pattern of the name)
pub struct TruncIExtSIToExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for TruncIExtSIToExtSI {
    const NAME: &'static str = "TruncIExtSIToExtSI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        trunc_of_ext(rw, op, false)
    }
}

/// `TruncIExtUIToExtUI` (upstream's canonicalization pattern of the name)
pub struct TruncIExtUIToExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for TruncIExtUIToExtUI {
    const NAME: &'static str = "TruncIExtUIToExtUI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        trunc_of_ext(rw, op, true)
    }
}

/// `TruncIShrSIToTrunciShrUI` (upstream's canonicalization pattern of the name)
pub struct TruncIShrSIToTrunciShrUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for TruncIShrSIToTrunciShrUI {
    const NAME: &'static str = "TruncIShrSIToTrunciShrUI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::TruncI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(shr) = def_of::<O, arith::ShRSI<'a>>(b, b.operand(op, 0)) else { return false };
        let (x, c) = operands2(b, shr);
        let Some(attr) = constant_of(b, c) else { return false };
        let Some(amount) = splat_int(b, c) else { return false };
        if elem_width(b, x) - elem_width(b, b.result(op, 0)) != amount.signed() as i64 {
            return false;
        }
        let exact = prop(b, shr, "isExact").is_some();
        let flags = prop(b, op, "overflowFlags");
        let (xty, cty) = (b.value_type(x).clone(), b.value_type(c).clone());
        let mut locs = vec![op];
        locs.extend(rw.ssa().defining_op(c));
        fuse_locs(rw, &locs);
        rw.set_before(op);
        let c2 = constant(rw, attr, cty);
        let s = put(rw, (arith::ShRUI { is_exact: exact, ..Default::default() }, arith::ShRUI::state(arith::ShRUIParts { lhs: x, rhs: c2, result: xty.clone() }, Vec::new(), None)));
        let rt = result_ty(rw.ssa(), op);
        replace_by(rw, op, (arith::TruncI { overflow_flags: flags, ..Default::default() }, arith::TruncI::state(arith::TruncIParts { input: s, in_ty: xty, out: rt }, Vec::new(), None)));
        true
    }
}
