//! `DestructurableAllocationOpInterface`: an op that allocates a memory slot of an aggregate sroa can split into smaller ones (upstream `DestructurableAllocationOpInterface`)

use super::*;

/// An op that allocates a memory slot of an aggregate sroa can split into one slot per part
/// (upstream `DestructurableAllocationOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait DestructurableAllocationOpInterface<'a, O: Registry>: mlircontext::Op {
    /// The slots it allocates sroa may split, each with the index and type of its parts (the
    /// slot's type of `DestructurableTypeInterface`); no IR change (`getDestructurableSlots`)
    fn get_destructurable_slots(ssa: &mlircontext::SSA<'a, O>, op: OpId, layout: &DataLayout) -> Vec<DestructurableMemorySlot<'a>>;

    /// An allocation of each part of the slot at `used`, made with `rw`, pushed on
    /// `new_allocators` where it may be split in turn; the slot of each index (`destructure`)
    fn destructure(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], new_allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)>;

    /// The slot split: the allocation erased where it is left unused; the allocator it is
    /// replaced by, if any (`handleDestructuringComplete`)
    fn handle_destructuring_complete(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>) -> Option<OpId>;
}

/// What is done with an op type of `DestructurableAllocationOpInterface` (it holds what it works on)
pub trait DestructurableAllocationOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: DestructurableAllocationOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `DestructurableAllocationOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait DestructurableAllocationOpInterfaceOps<'a, O: Registry> {
    fn destructurable_allocation_op_interface_index(&self) -> Option<u16>;

    fn destructurable_allocation_op_interface_visit<V: DestructurableAllocationOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `DestructurableAllocationOpInterfaceOps`
pub trait DestructurableAllocationOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: DestructurableAllocationOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> DestructurableAllocationOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: DestructurableAllocationOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: DestructurableAllocationOpInterfaceOps<'a, O>, Rest: DestructurableAllocationOpInterfaceDialects<'a, O>> DestructurableAllocationOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.destructurable_allocation_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: DestructurableAllocationOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::destructurable_allocation_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `DestructurableAllocationOpInterfaceOps`
pub trait DestructurableAllocationOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: DestructurableAllocationOpInterfaceDialects<'a, Self>;
}

impl<'a, O> DestructurableAllocationOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: DestructurableAllocationOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `DestructurableAllocationOpInterface` `op` is (`None`: it is not one); what `visit_destructurable_allocation_op_interface` takes
pub fn which_destructurable_allocation_op_interface<'a, O: DestructurableAllocationOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as DestructurableAllocationOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_destructurable_allocation_op_interface<'a, O: DestructurableAllocationOpInterfaceRegistry<'a>, V: DestructurableAllocationOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as DestructurableAllocationOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
