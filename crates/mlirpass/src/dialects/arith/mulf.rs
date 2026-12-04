//! `arith.mulf`: its fold (upstream `MulFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::MulF;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulF<'a>>> Fold<'a, O> for MulF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Mulf)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::MulF, benefit = 3)]
    fn mul_f_of_neg_f<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulF<'a>) -> bool {
        negf_pair(rw, op, true)
    }
