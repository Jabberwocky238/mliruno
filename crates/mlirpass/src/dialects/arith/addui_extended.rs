//! `arith.addui_extended`: its fold (upstream `AddUIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, AddUIExtended};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<AddUIExtended<'a>>> Fold<'a, O> for AddUIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::AdduiExtended)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::AddUIExtended<'a> {
    type Patterns = (AddUIExtendedToAddI, ());
}

// ---- canonicalization patterns ----

/// `AddUIExtendedToAddI` (upstream's canonicalization pattern of the name)
pub struct AddUIExtendedToAddI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for AddUIExtendedToAddI {
    const NAME: &'static str = "AddUIExtendedToAddI";

    fn matches(op: &O) -> bool {
        Contains::<arith::AddUIExtended<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        extended_to_plain(rw, op, IntBin::AddI)
    }
}
