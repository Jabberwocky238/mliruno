//! `arith.andi`: its fold (upstream `AndIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::AndI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<AndI<'a>>> Fold<'a, O> for AndI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Andi)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::AndI, benefit = 2)]
    fn and_i_and_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AndI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AndI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::And, merge_flags: false, new: IntBin::AndI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::AndI, benefit = 3, name = "AndOfExtUI")]
    fn and_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AndI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::AndI, true, Nneg::Either)
    }

    #[rewrite(arith::AndI, benefit = 3, name = "AndOfExtSI")]
    fn and_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AndI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::AndI, false, Nneg::Either)
    }
