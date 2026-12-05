//! `DestructurableAccessorOpInterface`: an op that accesses a memory slot sroa splits, rewired to its parts (upstream `DestructurableAccessorOpInterface`)

use super::*;

/// An op that accesses a memory slot sroa splits and can access its parts instead (upstream
/// `DestructurableAccessorOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait DestructurableAccessorOpInterface<'a, O: Registry>: mlircontext::Op {
    /// Whether it can access the parts of `slot` in place of the slot, the indices of the parts
    /// it uses pushed on `used`, the slots of its results that must be used safely on
    /// `must_be_safe`; no IR change (`canRewire`)
    fn can_rewire(ssa: &mlircontext::SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, must_be_safe: &mut Vec<MemorySlot<'a>>, layout: &DataLayout) -> bool;

    /// It made to access `subslots` (the slot of each used index) in place of the slot (`rewire`)
    fn rewire(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], layout: &DataLayout) -> Deletion;
}

/// What is done with an op type of `DestructurableAccessorOpInterface` (it holds what it works on)
pub trait DestructurableAccessorOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: DestructurableAccessorOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `DestructurableAccessorOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait DestructurableAccessorOpInterfaceOps<'a, O: Registry> {
    fn destructurable_accessor_op_interface_index(&self) -> Option<u16>;

    fn destructurable_accessor_op_interface_visit<V: DestructurableAccessorOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `DestructurableAccessorOpInterfaceOps`
pub trait DestructurableAccessorOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: DestructurableAccessorOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> DestructurableAccessorOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: DestructurableAccessorOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: DestructurableAccessorOpInterfaceOps<'a, O>, Rest: DestructurableAccessorOpInterfaceDialects<'a, O>> DestructurableAccessorOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.destructurable_accessor_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: DestructurableAccessorOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::destructurable_accessor_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `DestructurableAccessorOpInterfaceOps`
pub trait DestructurableAccessorOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: DestructurableAccessorOpInterfaceDialects<'a, Self>;
}

impl<'a, O> DestructurableAccessorOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: DestructurableAccessorOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `DestructurableAccessorOpInterface` `op` is (`None`: it is not one); what `visit_destructurable_accessor_op_interface` takes
pub fn which_destructurable_accessor_op_interface<'a, O: DestructurableAccessorOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as DestructurableAccessorOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_destructurable_accessor_op_interface<'a, O: DestructurableAccessorOpInterfaceRegistry<'a>, V: DestructurableAccessorOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as DestructurableAccessorOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
