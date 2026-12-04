//! `PromotableRegionOpInterface`

use super::*;

/// Describes an operation for which memory slots can be promoted to SSA values
/// within the operation's regions.
///
pub trait PromotableRegionOpInterface<'a>: Op<'a> {
    /// Returns true when the provided region of the operation can be analyzed
    /// for promotion. The provided region must be a child of the operation's
    /// region.
    /// The `hasValueStores` flag indicates whether the region contains
    /// store-like operations that write to the memory slot.
    ///
    fn is_region_promotable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, region: RegionId, has_value_stores: bool) -> bool;

    /// Called before processing the nested regions in the operation.
    ///
    /// Based on the `reachingDef` value representing the value in the memory
    /// slot at the entry into the operation, `setupPromotion` fills in the
    /// `regionsToProcess` with the reaching definition at the entry of
    /// all its promotable regions.
    ///
    /// `setupPromotion` is allowed to mutate
    /// the operation in place, including its nested regions, but cannot
    /// delete existing operations or modify successor-bearing terminators.
    /// Other mutations are not allowed.
    ///
    /// The `hasValueStores` flag indicates whether the regions contain
    /// `store`-like operations that write to the memory slot. This field can be
    /// used to reduce the amount of book-keeping required to track the reaching
    /// definitions.
    ///
    fn setup_promotion(&mut self, slot: &MemorySlot<'a>, reaching_def: ValueId, has_value_stores: bool) -> Vec<(RegionId, ValueId)>;
}
