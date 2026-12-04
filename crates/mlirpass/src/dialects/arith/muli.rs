//! `arith.muli`: its fold (upstream `MulIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::MulI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulI<'a>>> Fold<'a, O> for MulI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Muli)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::MulI, benefit = 2)]
    fn mul_i_mul_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::MulI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Mul, merge_flags: true, new: IntBin::MulI, const_first: false }.rewrite(rw, op)
    }
