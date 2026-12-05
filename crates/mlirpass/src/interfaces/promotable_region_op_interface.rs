//! `PromotableRegionOpInterface`: an op with regions a slot's promotion can go through (upstream `PromotableRegionOpInterface`)

use super::*;

/// An op with regions a slot's promotion can go through (upstream `PromotableRegionOpInterface`); associated functions (an op of it is read with `ssa.get::<Self>(op)`)
pub trait PromotableRegionOpInterface<'a, O: Registry>: mlircontext::Op {
    /// Whether `slot` can be promoted through `region`, `stores` whether something in it stores
    /// to the slot (`isRegionPromotable`)
    fn is_region_promotable(ssa: &mlircontext::SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, region: RegionId, stores: bool) -> bool;

    /// The regions' entry values of the slot made, `reaching` its value before the op
    /// (`setupPromotion`)
    fn setup_promotion(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool) -> Vec<(RegionId, ValueId)>;

    /// The slot's value after the op, `at_end` its value at the end of each block of its regions
    /// (`finalizePromotion`)
    fn finalize_promotion(rw: &mut crate::Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, reaching: ValueId, stores: bool, at_end: &BTreeMap<BlockId, Option<ValueId>>) -> ValueId;
}

/// What is done with an op type of `PromotableRegionOpInterface` (it holds what it works on)
pub trait PromotableRegionOpInterfaceVisitor<'a, O: Registry> {
    type Out;

    fn visit<T: PromotableRegionOpInterface<'a, O>>(self) -> Self::Out;
}

/// A dialect enum's `PromotableRegionOpInterface` (`mlirpass::interfaces!` writes it): which of its ops implement it,
/// and the visitor run on the type of one
pub trait PromotableRegionOpInterfaceOps<'a, O: Registry> {
    fn promotable_region_op_interface_index(&self) -> Option<u16>;

    fn promotable_region_op_interface_visit<V: PromotableRegionOpInterfaceVisitor<'a, O>>(index: u16, v: V) -> V::Out;
}

/// A type list of dialects (a registry's `Dialects`), each with its `PromotableRegionOpInterfaceOps`
pub trait PromotableRegionOpInterfaceDialects<'a, O: Registry> {
    /// The dialect of the list `x` is in (its position) and which of its ops of the interface
    fn which(x: &O) -> Option<(u16, u16)>;

    fn visit<V: PromotableRegionOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out;
}

impl<'a, O: Registry> PromotableRegionOpInterfaceDialects<'a, O> for () {
    #[inline]
    fn which(_: &O) -> Option<(u16, u16)> {
        None
    }

    fn visit<V: PromotableRegionOpInterfaceVisitor<'a, O>>(_: (u16, u16), _: V) -> V::Out {
        unreachable!("no dialect at this position")
    }
}

impl<'a, O: mlirformat::Embed<D>, D: PromotableRegionOpInterfaceOps<'a, O>, Rest: PromotableRegionOpInterfaceDialects<'a, O>> PromotableRegionOpInterfaceDialects<'a, O> for (D, Rest) {
    fn which(x: &O) -> Option<(u16, u16)> {
        match mlirformat::Embed::<D>::as_dialect(x) {
            Some(d) => d.promotable_region_op_interface_index().map(|i| (0, i)),
            None => Rest::which(x).map(|(k, i)| (k + 1, i)),
        }
    }

    fn visit<V: PromotableRegionOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
        match which {
            (0, i) => D::promotable_region_op_interface_visit(i, v),
            (k, i) => Rest::visit((k - 1, i), v),
        }
    }
}

/// A registry whose dialects all have their `PromotableRegionOpInterfaceOps`
pub trait PromotableRegionOpInterfaceRegistry<'a>: mlirformat::Registry<'a> {
    type Dialects: PromotableRegionOpInterfaceDialects<'a, Self>;
}

impl<'a, O> PromotableRegionOpInterfaceRegistry<'a> for O
where
    O: mlirformat::Registry<'a>,
    <O as mlirformat::Registry<'a>>::Dialects: PromotableRegionOpInterfaceDialects<'a, O>,
{
    type Dialects = <O as mlirformat::Registry<'a>>::Dialects;
}

/// Which op of `PromotableRegionOpInterface` `op` is (`None`: it is not one); what `visit_promotable_region_op_interface` takes
pub fn which_promotable_region_op_interface<'a, O: PromotableRegionOpInterfaceRegistry<'a>>(ssa: &mlircontext::SSA<'a, O>, op: OpId) -> Option<(u16, u16)> {
    <O as PromotableRegionOpInterfaceRegistry<'a>>::Dialects::which(ssa.op(op))
}

/// The visitor run on the type of the op `which` names
pub fn visit_promotable_region_op_interface<'a, O: PromotableRegionOpInterfaceRegistry<'a>, V: PromotableRegionOpInterfaceVisitor<'a, O>>(which: (u16, u16), v: V) -> V::Out {
    <O as PromotableRegionOpInterfaceRegistry<'a>>::Dialects::visit(which, v)
}
