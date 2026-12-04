//! `PromotableAliaserInterface`

use super::*;

/// Describes an operation that creates a transparent alias of a memory slot
/// accessed through one of its operands. Mem2Reg traverses chains of these
/// aliases to project slot values across them. This allows load and store
/// operations on the alias to be promoted as if they were directly accessing
/// the underlying slot.
///
/// Since an alias remains a blocking use of the underlying slot pointer, the
/// operation must also implement either `PromotableOpInterface` or
/// `PromotableMemOpInterface`. This ensures that mem2reg can remove the alias
/// after the slot has been promoted.
///
pub trait PromotableAliaserInterface<'a, C: Context>: OpInterface<'a> {
    /// Populates `newMemorySlots` with the memory slots this operation
    /// exposes by aliasing `parentSlot` (accessed via
    /// `aliasedSlotPointerOperand`). Each new slot's pointer must be a
    /// result of this operation, and its element type may differ from the
    /// parent's. Leave the vector empty if no alias is exposed. An operation
    /// can expose multiple aliases for the same parent slot.
    ///
    /// `parentSlot` is provided so that aliasers using opaque pointers can
    /// derive the new slot's element type from `parentSlot.elemType`.
    ///
    /// Exposing an alias requires implementing the two projection methods
    /// below to bridge values between the parent and new slot element types.
    /// If these projections cannot be performed, `newMemorySlots` must be left
    /// empty.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_promotable_slot_aliases(&self, cx: &C::Ir<'a>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>) -> Vec<MemorySlot<'a>>;

    /// Extracts the value of `aliasSlot` from `slotValue` (the value of
    /// `parentSlot`). Mem2Reg invokes this method when a load on the new slot
    /// requires the parent's value to be materialized with the new slot's
    /// element type.
    ///
    fn project_slot_value_to_alias_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>, alias_slot: &MemorySlot<'a>, slot_value: ValueId) -> ValueId;

    /// Reconstructs the value of `parentSlot` from `aliasValue` (a store to
    /// `aliasSlot`) and `reachingDef` (the parent slot's value immediately
    /// preceding the store). For full aliases, `reachingDef` can be ignored.
    /// For partial sub-aliases, it allows the result to be constructed by
    /// inserting `aliasValue` into `reachingDef`.
    ///
    fn project_alias_value_to_slot_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>, alias_slot: &MemorySlot<'a>, alias_value: ValueId, reaching_def: ValueId) -> ValueId;
}

impl<C: Context> Interface for dyn PromotableAliaserInterface<'static, C> {
    type Dyn<'a> = dyn PromotableAliaserInterface<'a, C> + 'a;
}
