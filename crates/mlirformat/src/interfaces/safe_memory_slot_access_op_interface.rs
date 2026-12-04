//! `SafeMemorySlotAccessOpInterface`

use super::*;

/// Describes operations using memory slots in a safe manner.
///
pub trait SafeMemorySlotAccessOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns whether all accesses in this operation to the provided slot are
    /// done in a safe manner. To be safe, the access must only access the slot
    /// inside the bounds that its type implies.
    ///
    /// If the safety of the accesses depends on the safety of the accesses to
    /// further memory slots, the result of this method will be conditioned to
    /// the safety of the accesses to the slots added by this method to
    /// `mustBeSafelyUsed`.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn ensure_only_safe_accesses(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>, data_layout: &C::DataLayout) -> Result<Vec<MemorySlot<'a>>, Error>;
}

impl<C: Context> Interface for dyn SafeMemorySlotAccessOpInterface<'static, C> {
    type Dyn<'a> = dyn SafeMemorySlotAccessOpInterface<'a, C> + 'a;
}
