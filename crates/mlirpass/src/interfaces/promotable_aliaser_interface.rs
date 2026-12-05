//! `PromotableAliaserInterface`: an op whose result aliases part of a slot (upstream `PromotableAliaserInterface`)

use super::*;

/// An op whose result aliases part of a slot (upstream `PromotableAliaserInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait PromotableAliaserInterface<'a, O: Registry>: mlircontext::Op {
    /// The slots its operand `operand` (a pointer into `parent`) makes aliases of
    fn get_promotable_slot_aliases(ssa: &mlircontext::SSA<'a, O>, op: OpId, operand: Operand, parent: &MemorySlot<'a>) -> Vec<MemorySlot<'a>>;

    /// `value`, of `parent`'s type, as `alias`'s (`projectToAlias`)
    fn project_to_alias(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, parent: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId;

    /// `value`, of `alias`'s type, put back into `reaching`, of `parent`'s (`projectToSlot`)
    fn project_to_slot(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, parent: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId, reaching: ValueId) -> ValueId;
}

/// What is done with an op type of `PromotableAliaserInterface` (it holds what it works on)
pub trait PromotableAliaserInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: PromotableAliaserInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `PromotableAliaserInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait PromotableAliaserInterfaceOps<'a, O: Registry> {
    fn promotable_aliaser_interface_index(&self) -> Option<u16>;

    fn promotable_aliaser_interface_visit<V: PromotableAliaserInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `PromotableAliaserInterfaceOps`
pub trait PromotableAliaserInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: PromotableAliaserInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> PromotableAliaserInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: PromotableAliaserInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: PromotableAliaserInterfaceOps<'a, O>, Rest: PromotableAliaserInterfaceDialects<'a, O>> PromotableAliaserInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.promotable_aliaser_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: PromotableAliaserInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::promotable_aliaser_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `PromotableAliaserInterfaceOps`
pub trait PromotableAliaserInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: PromotableAliaserInterfaceDialects<'a, Self>;
}

impl<'a, O> PromotableAliaserInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: PromotableAliaserInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `PromotableAliaserInterface` `op` is (`None`: it is not one); what `visit_promotable_aliaser_interface` takes
pub fn which_promotable_aliaser_interface<'a, O: PromotableAliaserInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as PromotableAliaserInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_promotable_aliaser_interface<'a, O: PromotableAliaserInterfaceRegistry<'a>, V: PromotableAliaserInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as PromotableAliaserInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
