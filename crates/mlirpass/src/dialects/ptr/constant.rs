//! `ptr.constant`: its fold (upstream `ConstantOp::fold`), in `_fold.rs` with the other ptr ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::ptr::ConstantOp;

use super::_fold::PtrRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: PtrRegistry<'a> + Contains<ConstantOp<'a>>> Fold<'a, O> for ConstantOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::constant(ssa, op)
    }
}
