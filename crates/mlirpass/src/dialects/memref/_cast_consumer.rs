//! The memref dialect's side of the memory space casts bubbled down (upstream `MemRefOps.cpp`'s
//! `bubbleDownCasts` and `MemorySpaceCastOpInterface` of `memref.memory_space_cast`): a
//! `memref.memory_space_cast` to the generic space is the only promotable cast; `memref.load` /
//! `memref.store` / `memref.atomic_rmw` take its source in place, the view-like ops are made again on the source and
//! cast back after.

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Mapping, OpId, Registry, ShapedKind, Type, ValueId, SSA};
use mlirformat::memref;

use crate::interfaces::MemorySpaceCastConsumerOpInterface;
use crate::rewrite::Rewriter;

/// `MemorySpaceCastOpInterface::getIfPromotableCast`: the `memref.memory_space_cast` defining `v`
/// whose result is in the generic memory space (`isSourcePromotable`)
fn promotable_cast<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
    let cast = ssa.defining_op(v).filter(|o| ssa.is::<memref::MemorySpaceCastOp<'a>>(*o))?;
    let Type::Shaped(s) = ssa.value_type(ssa.result(cast, 0)) else { return None };
    s.memory_space().is_none().then_some(cast)
}

/// `PtrLikeTypeInterface::clonePtrWith(space, std::nullopt)` of a memref: the type in memory
/// space `space`
fn with_space<'a>(ty: &Type<'a>, space: Option<&Attribute<'a>>) -> Option<Type<'a>> {
    let Type::Shaped(s) = ty else { return None };
    (s.kind == ShapedKind::MemRef).then_some(())?;
    let mut s = s.clone();
    s.extras.retain(|a| a.is_layout());
    s.extras.extend(space.cloned());
    Some(Type::Shaped(s))
}

/// `bubbleDownInPlaceMemorySpaceCastImpl`: operand `i` of `op`, made by a promotable cast, takes
/// the cast's source in place
pub(crate) fn bubble_down_in_place<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, i: usize) -> Option<Option<Vec<ValueId>>> {
    let cast = promotable_cast(rw.ssa(), rw.ssa().operands(op)[i])?;
    let source = rw.ssa().operand(cast, 0);
    rw.set_operand(op, i, source);
    Some(None)
}

/// `bubbleDownCastsPassthroughOpImpl`: of an op of one memref result whose operand `i` a
/// promotable cast makes, the op made again on the cast's source, its result in the source's
/// memory space, and cast back to the memory space of the cast's result
fn bubble_down_passthrough<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, i: usize) -> Option<Option<Vec<ValueId>>> {
    let ssa = rw.ssa();
    let cast = promotable_cast(ssa, ssa.operands(op)[i])?;
    let (source, target) = (ssa.operand(cast, 0), ssa.result(cast, 0));
    let space = |v: ValueId| match ssa.value_type(v) {
        Type::Shaped(s) => s.memory_space().cloned(),
        _ => None,
    };
    let result_ty = ssa.value_type(ssa.result(op, 0)).clone();
    let src_ty = with_space(&result_ty, space(source).as_ref())?;
    let tgt_ty = with_space(&result_ty, space(target).as_ref())?;
    // isValidMemorySpaceCast(tgt, src): a memref whose type in the source's space is the source's
    (with_space(&tgt_ty, space(source).as_ref()).as_ref() == Some(&src_ty)).then_some(())?;
    let loc = ssa.loc(cast).cloned();
    rw.set_before(op);
    let made = rw.clone_op(op, &mut Mapping::default());
    rw.set_operand(made, i, source);
    let new_result = rw.ssa().result(made, 0);
    rw.modify(made, |ssa| ssa.set_value_type(new_result, src_ty.clone()));
    let parts = memref::MemorySpaceCastOpParts { source: new_result, source_ty: src_ty, dest: tgt_ty };
    let back = rw.put(memref::MemorySpaceCastOp::default(), memref::MemorySpaceCastOp::state(parts, Vec::new(), loc));
    Some(Some(vec![back]))
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::LoadOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::StoreOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 1)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::AssumeAlignmentOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::CastOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::ReinterpretCastOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::ExpandShapeOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::CollapseShapeOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::ReshapeOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::SubViewOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::TransposeOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::ViewOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_passthrough(rw, op, 0)
    }
}

impl<'a, O: Registry + Contains<memref::MemorySpaceCastOp<'a>>> MemorySpaceCastConsumerOpInterface<'a, O> for memref::AtomicRMWOp<'a> {
    fn bubble_down_casts(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>> {
        bubble_down_in_place(rw, op, 1)
    }
}
