//! `arith.mulf`: its fold (upstream `MulFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, MulF};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<MulF<'a>>> Fold<'a, O> for MulF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Mulf)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::MulF<'a> {
    type Patterns = (MulFOfNegF, ());
}

// ---- canonicalization patterns ----

/// `MulFOfNegF` (upstream's canonicalization pattern of the name)
pub struct MulFOfNegF;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for MulFOfNegF {
    const NAME: &'static str = "MulFOfNegF";
    const BENEFIT: u16 = 3;

    fn matches(op: &O) -> bool {
        Contains::<arith::MulF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        negf_pair(rw, op, true)
    }
}
