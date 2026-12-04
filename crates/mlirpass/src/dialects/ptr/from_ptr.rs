//! `ptr.from_ptr`: its fold (upstream `FromPtrOp::fold`), in `_fold.rs` with the other ptr ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::ptr::FromPtrOp;

use super::_fold::PtrRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: PtrRegistry<'a> + Contains<FromPtrOp<'a>>> Fold<'a, O> for FromPtrOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::from_ptr(ssa, op)
    }
}
