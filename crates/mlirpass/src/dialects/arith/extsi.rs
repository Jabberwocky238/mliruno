//! `arith.extsi`: its fold (upstream `ExtSIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, ExtSI};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<ExtSI<'a>>> Fold<'a, O> for ExtSI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Extsi)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::ExtSI<'a> {
    type Patterns = (ExtSIOfExtUI, ());
}

// ---- canonicalization patterns ----

/// `ExtSIOfExtUI` (upstream's canonicalization pattern of the name)
pub struct ExtSIOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for ExtSIOfExtUI {
    const NAME: &'static str = "ExtSIOfExtUI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::ExtSI<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::ExtUI<'a>>(rw, op, Some(Cast::ExtUI))
    }
}
