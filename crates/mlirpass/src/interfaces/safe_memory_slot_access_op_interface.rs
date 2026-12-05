//! `SafeMemorySlotAccessOpInterface`: an op that uses a memory slot only within its bounds (upstream `SafeMemorySlotAccessOpInterface`)

use super::*;

/// An op that can tell it uses a memory slot only within its bounds (upstream
/// `SafeMemorySlotAccessOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait SafeMemorySlotAccessOpInterface<'a, O: Registry>: mlircontext::Op {
    /// Whether it accesses `slot` only within the slot's bounds, the slots of its results that
    /// must be used so too pushed on `must_be_safe` (`ensureOnlySafeAccesses`)
    fn ensure_only_safe_accesses(ssa: &mlircontext::SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, must_be_safe: &mut Vec<MemorySlot<'a>>, layout: &DataLayout) -> bool;
}

/// What is done with an op type of `SafeMemorySlotAccessOpInterface` (it holds what it works on)
pub trait SafeMemorySlotAccessOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: SafeMemorySlotAccessOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `SafeMemorySlotAccessOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait SafeMemorySlotAccessOpInterfaceOps<'a, O: Registry> {
    fn safe_memory_slot_access_op_interface_index(&self) -> Option<u16>;

    fn safe_memory_slot_access_op_interface_visit<V: SafeMemorySlotAccessOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `SafeMemorySlotAccessOpInterfaceOps`
pub trait SafeMemorySlotAccessOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: SafeMemorySlotAccessOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> SafeMemorySlotAccessOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: SafeMemorySlotAccessOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: SafeMemorySlotAccessOpInterfaceOps<'a, O>, Rest: SafeMemorySlotAccessOpInterfaceDialects<'a, O>> SafeMemorySlotAccessOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.safe_memory_slot_access_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: SafeMemorySlotAccessOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::safe_memory_slot_access_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `SafeMemorySlotAccessOpInterfaceOps`
pub trait SafeMemorySlotAccessOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: SafeMemorySlotAccessOpInterfaceDialects<'a, Self>;
}

impl<'a, O> SafeMemorySlotAccessOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: SafeMemorySlotAccessOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `SafeMemorySlotAccessOpInterface` `op` is (`None`: it is not one); what `visit_safe_memory_slot_access_op_interface` takes
pub fn which_safe_memory_slot_access_op_interface<'a, O: SafeMemorySlotAccessOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as SafeMemorySlotAccessOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_safe_memory_slot_access_op_interface<'a, O: SafeMemorySlotAccessOpInterfaceRegistry<'a>, V: SafeMemorySlotAccessOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as SafeMemorySlotAccessOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
