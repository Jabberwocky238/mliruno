//! `llvm.or`: its fold (upstream `OrOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::OrOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<OrOp<'a>>> Fold<'a, O> for OrOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::shl_or(ssa, op, c, false)
    }
}
