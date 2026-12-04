//! `llvm.bitcast`: its fold (upstream `BitcastOp::fold`), in `_fold.rs` with the other llvm ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::llvm::BitcastOp;

use super::_fold::LlvmRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: LlvmRegistry<'a> + Contains<BitcastOp<'a>>> Fold<'a, O> for BitcastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::chainable_cast::<O, BitcastOp<'a>>(ssa, op)
    }
}
