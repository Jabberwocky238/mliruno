//! `PromotableAllocationOpInterface`: an op that allocates a memory slot mem2reg can promote (upstream `PromotableAllocationOpInterface`)

use super::*;

/// An op that allocates a memory slot mem2reg can promote (upstream `PromotableAllocationOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait PromotableAllocationOpInterface<'a, O: Registry>: mlircontext::Op {
    /// The slots it allocates that may be promoted
    fn get_promotable_slots(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Vec<MemorySlot<'a>>;

    /// The value a slot holds before anything is stored to it, made with `rw`
    fn get_default_value(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>) -> ValueId;

    /// A block argument promotion added for the slot's value (`handleBlockArgument`)
    fn handle_block_argument(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, arg: ValueId) {
        let _ = (rw, op, slot, arg);
    }

    /// The slot promoted: the allocation erased where it is left unused; the allocator it is
    /// replaced by, if any (`handlePromotionComplete`)
    fn handle_promotion_complete(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, default: Option<ValueId>) -> Option<OpId>;
}

/// What is done with an op type of `PromotableAllocationOpInterface` (it holds what it works on)
pub trait PromotableAllocationOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: PromotableAllocationOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `PromotableAllocationOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait PromotableAllocationOpInterfaceOps<'a, O: Registry> {
    fn promotable_allocation_op_interface_index(&self) -> Option<u16>;

    fn promotable_allocation_op_interface_visit<V: PromotableAllocationOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `PromotableAllocationOpInterfaceOps`
pub trait PromotableAllocationOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: PromotableAllocationOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> PromotableAllocationOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: PromotableAllocationOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: PromotableAllocationOpInterfaceOps<'a, O>, Rest: PromotableAllocationOpInterfaceDialects<'a, O>> PromotableAllocationOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.promotable_allocation_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: PromotableAllocationOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::promotable_allocation_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `PromotableAllocationOpInterfaceOps`
pub trait PromotableAllocationOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: PromotableAllocationOpInterfaceDialects<'a, Self>;
}

impl<'a, O> PromotableAllocationOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: PromotableAllocationOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `PromotableAllocationOpInterface` `op` is (`None`: it is not one); what `visit_promotable_allocation_op_interface` takes
pub fn which_promotable_allocation_op_interface<'a, O: PromotableAllocationOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as PromotableAllocationOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_promotable_allocation_op_interface<'a, O: PromotableAllocationOpInterfaceRegistry<'a>, V: PromotableAllocationOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as PromotableAllocationOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
