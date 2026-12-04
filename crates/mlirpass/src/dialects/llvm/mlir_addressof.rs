//! `llvm.mlir.addressof`: its fold (upstream `AddressOfOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::AddressOfOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<AddressOfOp<'a>>> Fold<'a, O> for AddressOfOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        ssa.get::<AddressOfOp<'a>>(op).map_or(FoldResult::Failed, |o| Folded::Attr(o.global_name.clone()).into())
    }
}
