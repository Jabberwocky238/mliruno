//! `llvm.mlir.metadata_as_value`: its fold (upstream `MetadataAsValueOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::MetadataAsValueOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<MetadataAsValueOp<'a>>> Fold<'a, O> for MetadataAsValueOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        ssa.get::<MetadataAsValueOp<'a>>(op).map_or(FoldResult::Failed, |o| Folded::Attr(o.metadata.clone()).into())
    }
}
