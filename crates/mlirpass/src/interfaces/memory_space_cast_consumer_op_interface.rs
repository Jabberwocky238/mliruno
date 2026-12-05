//! `MemorySpaceCastConsumerOpInterface`: an op that sees through the memory space casts it consumes (upstream `MemorySpaceCastConsumerOpInterface`)

use super::*;

/// An op that can consume the source of a promotable memory space cast in place of its result
/// (upstream `MemorySpaceCastConsumerOpInterface`); associated functions
pub trait MemorySpaceCastConsumerOpInterface<'a, O: Registry>: mlircontext::Op {
    /// The casts of its operands bubbled down past it (`bubbleDownCasts`): `None` where it cannot
    /// (failure), `Some(None)` where it was changed in place, `Some(Some(values))` the values that
    /// replace its results (the op is left to the caller to replace)
    fn bubble_down_casts(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId) -> Option<Option<Vec<ValueId>>>;
}

/// What is done with an op type of `MemorySpaceCastConsumerOpInterface` (it holds what it works on)
pub trait MemorySpaceCastConsumerOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: MemorySpaceCastConsumerOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `MemorySpaceCastConsumerOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait MemorySpaceCastConsumerOpInterfaceOps<'a, O: Registry> {
    fn memory_space_cast_consumer_op_interface_index(&self) -> Option<u16>;

    fn memory_space_cast_consumer_op_interface_visit<V: MemorySpaceCastConsumerOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `MemorySpaceCastConsumerOpInterfaceOps`
pub trait MemorySpaceCastConsumerOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: MemorySpaceCastConsumerOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> MemorySpaceCastConsumerOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: MemorySpaceCastConsumerOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: MemorySpaceCastConsumerOpInterfaceOps<'a, O>, Rest: MemorySpaceCastConsumerOpInterfaceDialects<'a, O>> MemorySpaceCastConsumerOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.memory_space_cast_consumer_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: MemorySpaceCastConsumerOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::memory_space_cast_consumer_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `MemorySpaceCastConsumerOpInterfaceOps`
pub trait MemorySpaceCastConsumerOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: MemorySpaceCastConsumerOpInterfaceDialects<'a, Self>;
}

impl<'a, O> MemorySpaceCastConsumerOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: MemorySpaceCastConsumerOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `MemorySpaceCastConsumerOpInterface` `op` is (`None`: it is not one); what `visit_memory_space_cast_consumer_op_interface` takes
pub fn which_memory_space_cast_consumer_op_interface<'a, O: MemorySpaceCastConsumerOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as MemorySpaceCastConsumerOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_memory_space_cast_consumer_op_interface<'a, O: MemorySpaceCastConsumerOpInterfaceRegistry<'a>, V: MemorySpaceCastConsumerOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as MemorySpaceCastConsumerOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
