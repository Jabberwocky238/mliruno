//! `PromotableOpInterface`: an op that uses a promoted value and can stop using it (upstream `PromotableOpInterface`)

use super::*;

/// An op that uses a promoted value and can stop using it (upstream `PromotableOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait PromotableOpInterface<'a, O: Registry>: mlircontext::Op {
    /// Whether its uses `blocking` can go, the uses that must go with them pushed on
    /// `new_blocking` (`canUsesBeRemoved`)
    fn can_uses_be_removed(ssa: &mlircontext::SSA<'a, O>, op: OpId, blocking: &[Use], new_blocking: &mut Vec<Use>, layout: &DataLayout) -> bool;

    /// Its uses `blocking` removed (`removeBlockingUses`)
    fn remove_blocking_uses(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, blocking: &[Use]) -> Deletion;

    /// Whether it wants to see the values loads it depends on were replaced with
    /// (`requiresReplacedValues`)
    fn requires_replaced_values(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> bool {
        let _ = (ssa, op);
        false
    }

    /// The loads replaced and the values they were replaced with (`visitReplacedValues`)
    fn visit_replaced_values(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, replaced: &[(OpId, ValueId)]) {
        let _ = (rw, op, replaced);
    }
}

/// What is done with an op type of `PromotableOpInterface` (it holds what it works on)
pub trait PromotableOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: PromotableOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `PromotableOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait PromotableOpInterfaceOps<'a, O: Registry> {
    fn promotable_op_interface_index(&self) -> Option<u16>;

    fn promotable_op_interface_visit<V: PromotableOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `PromotableOpInterfaceOps`
pub trait PromotableOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: PromotableOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> PromotableOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: PromotableOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: PromotableOpInterfaceOps<'a, O>, Rest: PromotableOpInterfaceDialects<'a, O>> PromotableOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.promotable_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: PromotableOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::promotable_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `PromotableOpInterfaceOps`
pub trait PromotableOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: PromotableOpInterfaceDialects<'a, Self>;
}

impl<'a, O> PromotableOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: PromotableOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `PromotableOpInterface` `op` is (`None`: it is not one); what `visit_promotable_op_interface` takes
pub fn which_promotable_op_interface<'a, O: PromotableOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as PromotableOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_promotable_op_interface<'a, O: PromotableOpInterfaceRegistry<'a>, V: PromotableOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as PromotableOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
