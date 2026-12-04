//! `llvm.extractvalue`: its fold (upstream `ExtractValueOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::ExtractValueOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<ExtractValueOp<'a>>> Fold<'a, O> for ExtractValueOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::extract_value(ssa, op)
    }
}
