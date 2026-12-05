//! `memref.store`: its fold (upstream `MemRefOps.cpp`)

use mlircontext::{OpId, SSA};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: MemrefRegistry<'a>> Fold<'a, O> for memref::StoreOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op }.fold(MemrefFold::Store)
    }
}

impl<'a, O: MemrefRegistry<'a>> crate::PromotableMemOpInterface<'a, O> for memref::StoreOp<'a> {
    fn loads_from(_: &SSA<'a, O>, _: OpId, _: &mlirformat::MemorySlot<'a>) -> bool {
        false
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &mlirformat::MemorySlot<'a>) -> bool {
        memref::StoreOp::memref(ssa, op) == slot.ptr
    }

    /// The value it stores
    fn get_stored(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, _: &mlirformat::MemorySlot<'a>, _: mlircontext::ValueId) -> mlircontext::ValueId {
        memref::StoreOp::value(rw.ssa(), op)
    }

    /// Its one use of the slot, as its memref, storing a value of the slot's element type that is
    /// not the slot itself
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &mlirformat::MemorySlot<'a>, blocking: &[mlircontext::Use], _: &mut alloc::vec::Vec<mlircontext::Use>, _: &crate::DataLayout) -> bool {
        let [u] = blocking else { return false };
        let value = memref::StoreOp::value(ssa, op);
        ssa.operands(u.op)[u.index as usize] == slot.ptr && memref::StoreOp::memref(ssa, op) == slot.ptr && value != slot.ptr && *ssa.value_type(value) == slot.elem
    }

    /// The store goes
    fn remove_blocking_uses(_: &mut crate::Rewriter<'_, 'a, O>, _: OpId, _: &mlirformat::MemorySlot<'a>, _: &[mlircontext::Use], _: mlircontext::ValueId) -> mlirformat::Deletion {
        mlirformat::Deletion::Delete
    }
}
