//! `llvm.mlir.poison`: its fold (upstream `PoisonOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Attribute, Contains, OpId, SSA};
use mlirformat::llvm::PoisonOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Folded, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<PoisonOp<'a>>> Fold<'a, O> for PoisonOp<'a> {
    fn fold(_: &mut SSA<'a, O>, _: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folded::Attr(Attribute::dialect("llvm.poison", "")).into()
    }
}
