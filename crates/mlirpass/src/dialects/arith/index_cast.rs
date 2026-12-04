//! `arith.index_cast`: its fold (upstream `IndexCastOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, IndexCast};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<IndexCast<'a>>> Fold<'a, O> for IndexCast<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::IndexCast)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::IndexCast<'a> {
    type Patterns = (IndexCastOfExtSI, ());
}

// ---- canonicalization patterns ----

/// `IndexCastOfExtSI` (upstream's canonicalization pattern of the name)
pub struct IndexCastOfExtSI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for IndexCastOfExtSI {
    const NAME: &'static str = "IndexCastOfExtSI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::IndexCast<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::ExtSI<'a>>(rw, op, Some(Cast::IndexCast))
    }
}
