//! `arith.uitofp`: its fold (upstream `UIToFPOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, UIToFP};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<UIToFP<'a>>> Fold<'a, O> for UIToFP<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Uitofp)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::UIToFP<'a> {
    type Patterns = (UIToFPOfExtUI, ());
}

// ---- canonicalization patterns ----

/// `UIToFPOfExtUI` (upstream's canonicalization pattern of the name)
pub struct UIToFPOfExtUI;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for UIToFPOfExtUI {
    const NAME: &'static str = "UIToFPOfExtUI";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool {
        Contains::<arith::UIToFP<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        collapse::<O, arith::ExtUI<'a>>(rw, op, Some(Cast::UIToFP))
    }
}
