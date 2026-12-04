//! `arith.ori`: its fold (upstream `OrIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::OrI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<OrI<'a>>> Fold<'a, O> for OrI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Ori)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::OrI, benefit = 2)]
    fn or_i_or_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::OrI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::OrI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Or, merge_flags: false, new: IntBin::OrI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::OrI, benefit = 3, name = "OrOfExtUI")]
    fn or_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::OrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::OrI, true, Nneg::Both)
    }

    #[rewrite(arith::OrI, benefit = 3, name = "OrOfExtSI")]
    fn or_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::OrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::OrI, false, Nneg::Both)
    }
