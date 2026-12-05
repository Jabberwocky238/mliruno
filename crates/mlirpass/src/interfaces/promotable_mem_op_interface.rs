//! `PromotableMemOpInterface`: an op that loads from or stores to a memory slot (upstream `PromotableMemOpInterface`)

use super::*;

/// An op that loads from or stores to a memory slot (upstream `PromotableMemOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait PromotableMemOpInterface<'a, O: Registry>: mlircontext::Op {
    /// Whether it reads `slot`
    fn loads_from(ssa: &mlircontext::SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// Whether it writes `slot`
    fn stores_to(ssa: &mlircontext::SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// The value it stores to `slot`, `reaching` the slot's value before it (`getStored`)
    fn get_stored(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId) -> ValueId;

    /// Whether its uses `blocking` of the slot can go, the uses that must go with them pushed on
    /// `new_blocking` (`canUsesBeRemoved`)
    fn can_uses_be_removed(ssa: &mlircontext::SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, blocking: &[Use], new_blocking: &mut Vec<Use>, layout: &DataLayout) -> bool;

    /// Its uses `blocking` of the slot removed, `reaching` the slot's value at it
    /// (`removeBlockingUses`)
    fn remove_blocking_uses(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, blocking: &[Use], reaching: ValueId) -> Deletion;
}

/// What is done with an op type of `PromotableMemOpInterface` (it holds what it works on)
pub trait PromotableMemOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: PromotableMemOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `PromotableMemOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait PromotableMemOpInterfaceOps<'a, O: Registry> {
    fn promotable_mem_op_interface_index(&self) -> Option<u16>;

    fn promotable_mem_op_interface_visit<V: PromotableMemOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `PromotableMemOpInterfaceOps`
pub trait PromotableMemOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: PromotableMemOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> PromotableMemOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: PromotableMemOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: PromotableMemOpInterfaceOps<'a, O>, Rest: PromotableMemOpInterfaceDialects<'a, O>> PromotableMemOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.promotable_mem_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: PromotableMemOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::promotable_mem_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `PromotableMemOpInterfaceOps`
pub trait PromotableMemOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: PromotableMemOpInterfaceDialects<'a, Self>;
}

impl<'a, O> PromotableMemOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: PromotableMemOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `PromotableMemOpInterface` `op` is (`None`: it is not one); what `visit_promotable_mem_op_interface` takes
pub fn which_promotable_mem_op_interface<'a, O: PromotableMemOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as PromotableMemOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_promotable_mem_op_interface<'a, O: PromotableMemOpInterfaceRegistry<'a>, V: PromotableMemOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as PromotableMemOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
