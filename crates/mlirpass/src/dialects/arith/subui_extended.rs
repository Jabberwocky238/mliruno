//! `arith.subui_extended`: its fold (upstream `SubUIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::SubUIExtended;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SubUIExtended<'a>>> Fold<'a, O> for SubUIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::SubuiExtended)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::SubUIExtended, name = "SubUIExtendedToSubI")]
    fn sub_ui_extended_to_sub_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubUIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::SubI)
    }
