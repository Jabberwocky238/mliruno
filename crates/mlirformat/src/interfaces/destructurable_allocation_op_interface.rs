//! `DestructurableAllocationOpInterface`

use super::*;

/// Describes operations allocating memory slots of aggregates that can be
/// destructured into multiple smaller allocations.
///
pub trait DestructurableAllocationOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the list of slots for which destructuring should be attempted,
    /// specifying in which way the slot should be destructured into subslots.
    /// The subslots are indexed by attributes. This computes the type of the
    /// pointer for each subslot to be generated. The type of the memory slot
    /// must implement `DestructurableTypeInterface`.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_destructurable_slots(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<DestructurableMemorySlot<'a>>;

    /// Destructures this slot into multiple subslots. The newly generated slots
    /// may belong to a different allocator. The original slot must still exist
    /// at the end of this call. Only generates subslots for the indices found in
    /// `usedIndices` since all other subslots are unused.
    ///
    /// The builder is located at the beginning of the block where the slot
    /// pointer is defined.
    ///
    fn destructure(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, used_indices: &[Attribute<'a>]) -> (Vec<(Attribute<'a>, MemorySlot<'a>)>, Vec<OpId>);

    /// Hook triggered once the destructuring of a slot is complete, meaning the
    /// original slot is no longer being referred to and could be deleted.
    /// This will only be called for slots declared by this operation.
    ///
    /// Must return a new destructurable allocation op if this hook creates
    /// a new destructurable op, nullopt otherwise.
    ///
    fn handle_destructuring_complete(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>) -> Option<OpId>;
}

impl<C: Context> Interface for dyn DestructurableAllocationOpInterface<'static, C> {
    type Dyn<'a> = dyn DestructurableAllocationOpInterface<'a, C> + 'a;
}
