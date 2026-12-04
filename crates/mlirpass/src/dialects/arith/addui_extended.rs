//! `arith.addui_extended`: its fold (upstream `AddUIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::AddUIExtended;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<AddUIExtended<'a>>> Fold<'a, O> for AddUIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::AdduiExtended)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::AddUIExtended, name = "AddUIExtendedToAddI")]
    fn add_ui_extended_to_add_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddUIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::AddI)
    }
