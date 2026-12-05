//! `bufferization.to_tensor`: its fold and canonicalization pattern (upstream `ToTensorOp::fold`,
//! `ToTensorOp::getCanonicalizationPatterns`)

use mlircontext::{OpId, SSA};
use mlirformat::bufferization;

use super::_canonicalize::{def_of, BufferizationRegistry, DimOfToTensorFolder};
use crate::rewrite::{Canonicalize, Fold, FoldResult, Folded, Operands};

/// A `to_tensor` right after the `to_buffer` of a tensor, in one block, is that tensor
impl<'a, O: BufferizationRegistry<'a>> Fold<'a, O> for bufferization::ToTensorOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        let Some(m) = def_of::<O, bufferization::ToBufferOp<'a>>(ssa, ssa.operand(op, 0)) else { return FoldResult::Failed };
        let same_block = ssa.parent_block(m).is_some() && ssa.parent_block(m) == ssa.parent_block(op);
        if same_block && ssa.next_op(m) == Some(op) {
            return Folded::Value(ssa.operand(m, 0)).into();
        }
        FoldResult::Failed
    }
}

impl<'a, O: BufferizationRegistry<'a>> Canonicalize<'a, O> for bufferization::ToTensorOp<'a> {
    type Patterns = (DimOfToTensorFolder, ());
}
