//! `memref.alloca`: its canonicalization patterns (upstream `MemRefOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::AllocaOp<'a> {
    type Patterns = (SimplifyAllocaConst, (SimplifyDeadAlloca, ()));
}

/// `SimplifyAllocaConst` (upstream's canonicalization pattern of the name)
/// (`SimplifyAllocConst` of an alloca)
pub struct SimplifyAllocaConst;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyAllocaConst {
    const NAME: &'static str = "SimplifyAllocaConst";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_alloc_const(rw, op)
    }
}

/// `SimplifyDeadAlloca` (upstream's canonicalization pattern of the name)
/// (`SimplifyDeadAlloc` of an alloca)
pub struct SimplifyDeadAlloca;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for SimplifyDeadAlloca {
    const NAME: &'static str = "SimplifyDeadAlloca";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_dead_alloc(rw, op)
    }
}

/// The element type of a memref of one element of static shape (what mem2reg promotes)
fn single_element<'a>(ty: &mlircontext::Type<'a>) -> Option<mlircontext::Type<'a>> {
    let mlircontext::Type::Shaped(s) = ty else { return None };
    (s.kind == mlircontext::ShapedKind::MemRef && ty.element_count() == Some(1)).then(|| (*s.elem).clone())
}

impl<'a, O: MemrefRegistry<'a> + Contains<mlirformat::ub::PoisonOp<'a>>> crate::PromotableAllocationOpInterface<'a, O> for memref::AllocaOp<'a> {
    /// Its memref, where it holds one element of static shape
    fn get_promotable_slots(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> alloc::vec::Vec<mlirformat::MemorySlot<'a>> {
        let ptr = ssa.result(op, 0);
        single_element(ssa.value_type(ptr)).map(|elem| mlirformat::MemorySlot { ptr, elem }).into_iter().collect()
    }

    /// `ub.poison` of the element type
    fn get_default_value(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &mlirformat::MemorySlot<'a>) -> mlircontext::ValueId {
        use mlirformat::ub;
        let loc = rw.ssa().loc(op).cloned();
        rw.put(ub::PoisonOp::default(), ub::PoisonOp::state(ub::PoisonOpParts { result: slot.elem.clone() }, alloc::vec::Vec::new(), loc))
    }

    /// The alloca erased, and the default value where nothing uses it
    fn handle_promotion_complete(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &mlirformat::MemorySlot<'a>, default: Option<mlircontext::ValueId>) -> Option<OpId> {
        if let Some(d) = default.filter(|d| rw.ssa().uses(*d).is_empty()).and_then(|d| rw.ssa().defining_op(d)) {
            rw.erase_op(d);
        }
        rw.erase_op(op);
        None
    }
}
