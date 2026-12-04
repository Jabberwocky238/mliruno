//! `PromotableMemOpInterface`

use super::*;

/// Describes an operation that can load from memory slots and/or store
/// to memory slots.
///
/// For a memory operation on a slot to be valid, it must strictly operate
/// within the bounds of the slot.
///
/// If the same operation does both loads and stores on the same slot, the
/// load must semantically happen first.
///
pub trait PromotableMemOpInterface<'a>: Op<'a> {
    /// Gets whether this operation loads from the specified slot.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn loads_from<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// Gets whether this operation stores to the specified slot.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn stores_to<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool;
}
