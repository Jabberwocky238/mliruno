//! `DestructurableAccessorOpInterface`

use super::*;

/// Describes operations that can access a sub-element of a destructurable slot.
///
pub trait DestructurableAccessorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// For a given destructurable memory slot, returns whether this operation can
    /// rewire its uses of the slot to use the slots generated after
    /// destructuring. This may involve creating new operations.
    ///
    /// This method must also register the indices it will access within the
    /// `usedIndices` set. If the accessor generates new slots mapping to
    /// subelements, they must be registered in `mustBeSafelyUsed` to ensure
    /// they are used in a safe manner.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn can_rewire(&self, cx: &C::Ir<'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, data_layout: &C::DataLayout) -> (bool, Vec<Attribute<'a>>, Vec<MemorySlot<'a>>);

    /// Rewires the use of a slot to the generated subslots, without deleting
    /// any operation. Returns whether the accessor should be deleted.
    ///
    /// Deletion of operations is not allowed, only the accessor can be
    /// scheduled for deletion by returning the appropriate value.
    ///
    fn rewire(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, data_layout: &C::DataLayout) -> (Deletion, Vec<(Attribute<'a>, MemorySlot<'a>)>);
}

impl<C: Context> Interface for dyn DestructurableAccessorOpInterface<'static, C> {
    type Dyn<'a> = dyn DestructurableAccessorOpInterface<'a, C> + 'a;
}
