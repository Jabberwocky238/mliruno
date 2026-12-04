//! `arith.mului_extended`: its fold (upstream `MulUIExtendedOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, MulUIExtended};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulUIExtended<'a>>> Fold<'a, O> for MulUIExtended<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::MuluiExtended)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::MulUIExtended<'a> {
    type Patterns = (MulUIExtendedToMulI, ());
}

// ---- canonicalization patterns ----

/// `MulUIExtendedToMulI` (upstream's canonicalization pattern of the name)
pub struct MulUIExtendedToMulI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for MulUIExtendedToMulI {
    const NAME: &'static str = "MulUIExtendedToMulI";

    fn matches(op: &O) -> bool {
        Contains::<arith::MulUIExtended<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        extended_to_plain(rw, op, IntBin::MulI)
    }
}
