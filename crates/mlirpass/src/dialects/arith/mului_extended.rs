//! `arith.mului_extended`: its fold (upstream `MulUIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::MulUIExtended;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulUIExtended<'a>>> Fold<'a, O> for MulUIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::MuluiExtended)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::MulUIExtended, name = "MulUIExtendedToMulI")]
    fn mul_ui_extended_to_mul_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulUIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::MulI)
    }
