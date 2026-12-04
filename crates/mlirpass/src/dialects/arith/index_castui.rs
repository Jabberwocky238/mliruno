//! `arith.index_castui`: its fold (upstream `IndexCastUIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, IndexCastUI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<IndexCastUI<'a>>> Fold<'a, O> for IndexCastUI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::IndexCastui)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::IndexCastUI<'a> {
    type Patterns = (IndexCastUIOfExtUI, ());
}

// ---- canonicalization patterns ----

/// `IndexCastUIOfExtUI` (upstream's canonicalization pattern of the name)
pub struct IndexCastUIOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for IndexCastUIOfExtUI {
    const NAME: &'static str = "IndexCastUIOfExtUI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::IndexCastUI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::ExtUI<'a>>(rw, op, Some(Cast::IndexCastUI))
    }
}
