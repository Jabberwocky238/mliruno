//! `memref.load`: its fold (upstream `MemRefOps.cpp`)

use mlircontext::{OpId, SSA};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::LoadOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::Load)
    }
}

impl<'a, O: MemrefRegistry<'a>> crate::PromotableMemOpInterface<'a, O> for memref::LoadOp<'a> {
    fn loads_from(ssa: &SSA<'a, O>, op: OpId, slot: &mlirformat::MemorySlot<'a>) -> bool {
        memref::LoadOp::memref(ssa, op) == slot.ptr
    }

    fn stores_to(_: &SSA<'a, O>, _: OpId, _: &mlirformat::MemorySlot<'a>) -> bool {
        false
    }

    fn get_stored(_: &mut crate::Rewriter<'_, 'a, O>, _: OpId, _: &mlirformat::MemorySlot<'a>, _: mlircontext::ValueId) -> mlircontext::ValueId {
        unreachable!("getStored is not asked of memref.load (it stores nothing)")
    }

    /// Its one use of the slot, as its memref, the result of the slot's element type
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &mlirformat::MemorySlot<'a>, blocking: &[mlircontext::Use], _: &mut alloc::vec::Vec<mlircontext::Use>, _: &crate::DataLayout) -> bool {
        let [u] = blocking else { return false };
        ssa.operands(u.op)[u.index as usize] == slot.ptr && memref::LoadOp::memref(ssa, op) == slot.ptr && *ssa.value_type(ssa.result(op, 0)) == slot.elem
    }

    /// Its result replaced by the slot's value at it; the load goes
    fn remove_blocking_uses(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, _: &mlirformat::MemorySlot<'a>, _: &[mlircontext::Use], reaching: mlircontext::ValueId) -> mlirformat::Deletion {
        let r = rw.ssa().result(op, 0);
        rw.replace_all_uses(r, reaching);
        mlirformat::Deletion::Delete
    }
}
