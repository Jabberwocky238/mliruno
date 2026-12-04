//! `PromotableAllocationOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/MemorySlotInterfaces.td` defines it.

/// Describes an operation allocating a memory slot that can be promoted into
/// SSA values.
///
pub trait PromotableAllocationOpInterface<'a>: Op<'a> {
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
    fn get_promotable_slots<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<MemorySlot<'a>>;
}
