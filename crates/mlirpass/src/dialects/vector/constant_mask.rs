//! `vector.constant_mask`: its fold (upstream `ConstantMaskOp::fold`, in `_canonicalize.rs` with the other vector ops')

use mlircontext::{OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::ConstantMaskOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::ConstantMask)
    }
}
