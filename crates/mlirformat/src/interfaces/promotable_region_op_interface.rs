//! `PromotableRegionOpInterface`

use super::*;

/// Describes an operation for which memory slots can be promoted to SSA values
/// within the operation's regions.
///
pub trait PromotableRegionOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns true when the provided region of the operation can be analyzed
    /// for promotion. The provided region must be a child of the operation's
    /// region.
    /// The `hasValueStores` flag indicates whether the region contains
    /// store-like operations that write to the memory slot.
    ///
    fn is_region_promotable(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>, region: RegionId, has_value_stores: bool) -> bool;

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

    /// Called once the reaching definitions have been computed for all the
    /// regions, but before the actual removal of the blocking uses.
    ///
    /// Returns the new reaching definition at the exit of the operation. For
    /// this purpose, mutation of the operation is allowed under the following
    /// constraints:
    /// 1. If a region is deleted, all of its content must have been moved out
    ///    (not copied) to a new empty region that remains valid after the
    ///    deletion.
    /// 2. Mutation must not change control flow within or between existing or
    ///    moved regions. This includes adding, removing or reordering blocks.
    /// 3. Mutation must not modify or add operations that interact with the
    ///    value of the slot.
    ///
    /// As an example, in order to add new results to the region operation, it
    /// is allowed to clone the operation without regions, move (without
    /// copying) the old region content into the new regions, and delete the
    /// original operation.
    ///
    /// The `entryReachingDef` is the reaching definition at the entry of the
    /// region operation.
    ///
    /// The `reachingAtBlockEnd` map contains the reaching definitions after all
    /// the terminators within the regions of the operation. If a block of the
    /// region is not present in the map, it is either dead code or within a
    /// region that does not interact with the value of the slot.
    ///
    /// The `hasValueStores` flag indicates whether the regions contain
    /// `store`-like operations that write to the memory slot. This field can be
    /// used to reduce the amount of book-keeping required to track the reaching
    /// definitions.
    ///
    fn finalize_promotion(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, entry_reaching_def: ValueId, has_value_stores: bool, reaching_at_block_end: &[(BlockId, ValueId)]) -> ValueId;
}

impl<C: Context> Interface for dyn PromotableRegionOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableRegionOpInterface<'a, C> + 'a;
}
