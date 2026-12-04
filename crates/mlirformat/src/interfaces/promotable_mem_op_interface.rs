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
pub trait PromotableMemOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Gets whether this operation loads from the specified slot.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn loads_from(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// Gets whether this operation stores to the specified slot.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn stores_to(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// Gets the value stored to the provided memory slot, or returns a null
    /// value if this operation does not store to this slot. An operation
    /// storing a value to a slot must always be able to provide the value it
    /// stores. This method is only called once per slot promotion, and only
    /// on operations that store to the slot according to the `storesTo` method.
    ///
    /// The returned value must dominate the memory operation. This ensures
    /// that new uses inserted by `visitReplacedValues` after the memory
    /// operation are properly dominated.
    ///
    /// The builder is positioned immediately before the memory operation on
    /// call. No IR deletion is allowed in this method. IR mutations must not
    /// introduce new uses of the memory slot. Existing control flow must not
    /// be modified.
    ///
    fn get_stored(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, reaching_def: ValueId, data_layout: &C::DataLayout) -> ValueId;

    /// Checks that this operation can be promoted to no longer use the provided
    /// blocking uses, in the context of promoting `slot`.
    ///
    /// If the removal procedure of the use will require that other uses get
    /// removed, that dependency should be added to the `newBlockingUses`
    /// argument. Dependent uses must only be uses of results of this operation.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn can_uses_be_removed(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>, blocking_uses: &[Operand], datalayout: &C::DataLayout) -> (bool, Vec<Operand>);

    /// Transforms IR to ensure that the current operation does not use the
    /// provided memory slot anymore. `reachingDefinition` contains the value
    /// currently stored in the provided memory slot, immediately before the
    /// current operation.
    ///
    /// During the transformation, *no operation should be deleted*.
    /// The operation can only schedule its own deletion by returning the
    /// appropriate `DeletionKind`. The deletion must be legal assuming the
    /// blocking uses passed through the `newBlockingUses` list in
    /// `canUseBeRemoved` have been removed.
    ///
    /// After calling this method, the blocking uses should have disappeared
    /// or this operation should have scheduled its own deletion.
    ///
    /// This method will only be called after ensuring promotion is allowed via
    /// `canUseBeRemoved`. The requested blocking use removal may or may not
    /// have been done at the point of calling this method, but it will be done
    /// eventually.
    ///
    /// The builder is located after the promotable operation on call.
    ///
    fn remove_blocking_uses(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, blocking_uses: &[Operand], reaching_definition: ValueId, data_layout: &C::DataLayout) -> Deletion;
}

impl<C: Context> Interface for dyn PromotableMemOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableMemOpInterface<'a, C> + 'a;
}
