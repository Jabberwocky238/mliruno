//! `llvm.shufflevector`: its fold (upstream `ShuffleVectorOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::ShuffleVectorOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<ShuffleVectorOp<'a>>> Fold<'a, O> for ShuffleVectorOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::shuffle_vector(ssa, op)
    }
}
