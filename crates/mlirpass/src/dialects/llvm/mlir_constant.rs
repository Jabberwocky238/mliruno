//! `llvm.mlir.constant`: its fold (upstream `ConstantOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::ConstantOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<ConstantOp<'a>>> Fold<'a, O> for ConstantOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        ssa.get::<ConstantOp<'a>>(op).map_or(FoldResult::Failed, |o| Folded::Attr(o.value.clone()).into())
    }
}
