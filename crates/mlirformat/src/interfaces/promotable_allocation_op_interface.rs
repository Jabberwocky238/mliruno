//! `PromotableAllocationOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/MemorySlotInterfaces.td` defines it.

/// Describes an operation allocating a memory slot that can be promoted into
/// SSA values.
///
pub trait PromotableAllocationOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a list of memory slots for which promotion should be attempted.
    /// This only considers the local semantics of the allocator, ignoring
    /// whether the slot pointer is properly used or not. This allocator is the
    /// "owner" of the returned slots, meaning no two allocators should return
    /// the same slot. The content of the memory slot must only be reachable
    /// using loads and stores to the provided slot pointer, no aliasing is
    /// allowed.
    ///
    /// Promotion of the slot will lead to the slot pointer no longer being
    /// used, leaving the content of the memory slot unreachable.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_promotable_slots(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<MemorySlot<'a>>;

    /// Provides the default Value of this memory slot. The provided Value
    /// will be used as the reaching definition of loads done before any store.
    /// This Value must outlive the promotion and dominate all the uses of this
    /// slot's pointer. The provided builder can be used to create the default
    /// value on the fly.
    ///
    /// The builder is located at the beginning of the block where the slot
    /// pointer is defined.
    ///
    fn get_default_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>) -> ValueId;

    /// Hook triggered for every new block argument added to a block.
    /// This will only be called for slots declared by this operation.
    /// This function is called after removal of blocking uses, meaning
    /// only operations that will be deleted remain users of the slot.
    ///
    /// The builder is located at the beginning of the block on call. All IR
    /// mutations must happen through the builder.
    ///
    fn handle_block_argument(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, argument: ValueId);

    /// Hook triggered once the promotion of a slot is complete. This can
    /// also clean up the created default value if necessary. The default
    /// value may be a null value if no default value was created.
    /// This will only be called for slots declared by this operation.
    ///
    /// Must return a new promotable allocation op if this operation produced
    /// multiple promotable slots, nullopt otherwise.
    ///
    fn handle_promotion_complete(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, default_value: ValueId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn PromotableAllocationOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableAllocationOpInterface<'a, C> + 'a;
}
