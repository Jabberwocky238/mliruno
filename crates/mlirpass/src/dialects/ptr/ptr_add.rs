//! `ptr.ptr_add`: its fold (upstream `PtrAddOp::fold`), in `_fold.rs` with the other ptr ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::ptr::PtrAddOp;

use super::_fold::PtrRegistry;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: PtrRegistry<'a> + Contains<PtrAddOp<'a>>> Fold<'a, O> for PtrAddOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::ptr_add(ssa, op, c)
    }
}
