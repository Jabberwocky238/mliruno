//! `llvm.mlir.undef`: its fold (upstream `UndefOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Attribute, Contains, OpId, SSA};
use mlirformat::llvm::UndefOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<UndefOp<'a>>> Fold<'a, O> for UndefOp<'a> {
    fn fold(_: &mut SSA<'a, O>, _: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folded::Attr(Attribute::dialect("llvm.undef", "")).into()
    }
}
