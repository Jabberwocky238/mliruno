//! `arith.divf`: its fold (upstream `DivFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, DivF};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<DivF<'a>>> Fold<'a, O> for DivF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Divf)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::DivF<'a> {
    type Patterns = (DivFOfNegF, ());
}

// ---- canonicalization patterns ----

/// `DivFOfNegF` (upstream's canonicalization pattern of the name)
pub struct DivFOfNegF;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for DivFOfNegF {
    const NAME: &'static str = "DivFOfNegF";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::DivF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        negf_pair(rw, op, false)
    }
}
