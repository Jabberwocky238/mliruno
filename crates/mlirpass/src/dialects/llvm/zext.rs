//! `llvm.zext`: its fold (upstream `ZExtOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::ZExtOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<ZExtOp<'a>>> Fold<'a, O> for ZExtOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::zext(ssa, op, c)
    }
}
