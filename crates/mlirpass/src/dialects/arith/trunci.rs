//! `arith.trunci`: its fold (upstream `TruncIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::TruncI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<TruncI<'a>>> Fold<'a, O> for TruncI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Trunci)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::TruncI, benefit = 2, name = "TruncIExtSIToExtSI")]
    fn trunc_i_ext_si_to_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncI<'a>) -> bool {
        trunc_of_ext(rw, op, false)
    }

    #[rewrite(arith::TruncI, benefit = 2, name = "TruncIExtUIToExtUI")]
    fn trunc_i_ext_ui_to_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncI<'a>) -> bool {
        trunc_of_ext(rw, op, true)
    }

    #[rewrite(arith::TruncI, benefit = 2, name = "TruncIShrSIToTrunciShrUI")]
    fn trunc_i_shr_si_to_trunci_shr_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncI<'a>) -> bool {
        let b = &*rw.body;
        let Some(shr) = b.def_of::<arith::ShRSI>(b[op].operands()[0]) else { return false };
        let (x, c) = b.operands2(shr);
        let Some(attr) = b.constant_of(c) else { return false };
        let Some(amount) = b.splat_int(c) else { return false };
        if b.elem_width(x) - b.elem_width(b[op].results[0]) != amount.signed() as i64 {
            return false;
        }
        let exact = b[shr].get("isExact").is_some();
        let flags = b[op].get("overflowFlags");
        let (xty, cty) = (b[x].ty.clone(), b[c].ty.clone());
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(c));
        rw.fuse_locs(&locs);
        rw.set_before(op);
        let c2 = rw.constant(attr, cty);
        let s = rw.put(arith::ShRUI { lhs: x, rhs: c2, is_exact: exact, result: xty.clone(), ..Default::default() });
        let rt = rw.body.result_ty(op);
        rw.replace_by(op, arith::TruncI { input: s, overflow_flags: flags, in_ty: xty, out: rt, ..Default::default() });
        true
    }
