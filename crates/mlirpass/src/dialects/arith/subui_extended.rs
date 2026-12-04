//! `arith.subui_extended`: its fold (upstream `SubUIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, SubUIExtended};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SubUIExtended<'a>>> Fold<'a, O> for SubUIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::SubuiExtended)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::SubUIExtended<'a> {
    type Patterns = (SubUIExtendedToSubI, ());
}

// ---- canonicalization patterns ----

/// `SubUIExtendedToSubI` (upstream's canonicalization pattern of the name)
pub struct SubUIExtendedToSubI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubUIExtendedToSubI {
    const NAME: &'static str = "SubUIExtendedToSubI";

    fn matches(op: &O) -> bool {
        Contains::<arith::SubUIExtended<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        extended_to_plain(rw, op, IntBin::SubI)
    }
}
