//! `llvm.addrspacecast`: its fold (upstream `AddrSpaceCastOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::AddrSpaceCastOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<AddrSpaceCastOp<'a>>> Fold<'a, O> for AddrSpaceCastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::chainable_cast::<O, AddrSpaceCastOp<'a>>(ssa, op)
    }
}
