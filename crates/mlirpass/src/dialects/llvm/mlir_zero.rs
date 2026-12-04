//! `llvm.mlir.zero`: its fold (upstream `ZeroOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::ZeroOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<ZeroOp<'a>>> Fold<'a, O> for ZeroOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::zero(ssa, op)
    }
}
