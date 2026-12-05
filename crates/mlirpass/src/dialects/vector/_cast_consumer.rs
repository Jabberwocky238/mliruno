//! The vector dialect's side of the memory space casts bubbled down (upstream `VectorOps.cpp`'s
//! `bubbleDownCasts`): its memory accesses take the source of a promotable cast of their base in
//! place; a transfer only where its base is a memref (`hasPureBufferSemantics`).

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Registry, ShapedKind, Type, ValueId};
use mlirformat::{memref, vector};

use crate::dialects::memref::bubble_down_in_place;
use crate::interfaces::MemorySpaceCastConsumerOpInterface;
use crate::rewrite::Rewriter;

/// `hasPureBufferSemantics` of a transfer whose base is operand `i`
fn on_buffer<'a, O: Registry>(rw: &Rewriter<'_, 'a, O>, op: OpId, i: usize) -> bool {
    matches!(rw.ssa().value_type(rw.ssa().operands(op)[i]), Type::Shaped(s) if s.kind == ShapedKind::MemRef)
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::TransferReadOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        on_buffer(rw, op, 0).then_some(())?;
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::TransferWriteOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        on_buffer(rw, op, 1).then_some(())?;
        bubble_down_in_place(rw, op, 1)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::LoadOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::StoreOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 1)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::MaskedLoadOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::MaskedStoreOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::GatherOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::ScatterOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::ExpandLoadOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for vector::CompressStoreOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}
