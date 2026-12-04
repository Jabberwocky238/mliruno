//! `arith.divf`: its fold (upstream `DivFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::DivF;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<DivF<'a>>> Fold<'a, O> for DivF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Divf)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::DivF, benefit = 3)]
    fn div_f_of_neg_f<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::DivF<'a>) -> bool {
        negf_pair(rw, op, false)
    }
