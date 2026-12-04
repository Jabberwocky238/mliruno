//! `ptr.to_ptr`: its fold (upstream `ToPtrOp::fold`), in `_fold.rs` with the other ptr ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::ptr::ToPtrOp;

use super::_fold::PtrRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: PtrRegistry<'a> + Contains<ToPtrOp<'a>>> Fold<'a, O> for ToPtrOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::to_ptr(ssa, op)
    }
}
