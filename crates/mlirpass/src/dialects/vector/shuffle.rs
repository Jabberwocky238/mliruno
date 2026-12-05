//! `vector.shuffle`: its fold (upstream `ShuffleOp::fold`, in `_canonicalize.rs` with the other vector ops')

use mlircontext::{OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::Shuffle<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Shuffle)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::Shuffle<'a> {
    type Patterns = (ShuffleSplat, (ShuffleInterleave, (Canonicalize0DShuffleOp, (FoldUnusedShuffleOperand, ()))));
}
