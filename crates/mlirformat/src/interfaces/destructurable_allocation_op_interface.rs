//! `DestructurableAllocationOpInterface`

use super::*;

/// Describes operations allocating memory slots of aggregates that can be
/// destructured into multiple smaller allocations.
///
pub trait DestructurableAllocationOpInterface<'a>: Op<'a> {
    /// Returns the list of slots for which destructuring should be attempted,
    /// specifying in which way the slot should be destructured into subslots.
    /// The subslots are indexed by attributes. This computes the type of the
    /// pointer for each subslot to be generated. The type of the memory slot
    /// must implement `DestructurableTypeInterface`.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_destructurable_slots<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<DestructurableMemorySlot<'a>>;
}
