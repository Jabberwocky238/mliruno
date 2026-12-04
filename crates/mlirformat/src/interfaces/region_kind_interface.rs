//! `RegionKindInterface`

use super::*;

// As upstream's `mlir/IR/RegionKindInterface.td` defines it.

/// Interface for operations to describe the abstract semantics of
/// their regions. Currently, two kinds of regions are
/// supported. RegionKind::Graph represents a graph region without
/// control flow semantics. RegionKind::SSACFG represents an
/// [SSA-style control flow](../LangRef.md/#modeling-control-flow) region
/// with basic blocks, sequential semantics, and reachability.
///
pub trait RegionKindInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the kind of the region with the given index inside this operation.
    ///
    fn get_region_kind(&self, cx: &C::Ir<'a>, op: OpId, index: u32) -> RegionKind;

    /// Return true if the kind of the given region requires the SSA-Dominance property
    fn has_ssa_dominance(&self, cx: &C::Ir<'a>, op: OpId, index: u32) -> bool;
}

impl<C: Context> Interface for dyn RegionKindInterface<'static, C> {
    type Dyn<'a> = dyn RegionKindInterface<'a, C> + 'a;
}
