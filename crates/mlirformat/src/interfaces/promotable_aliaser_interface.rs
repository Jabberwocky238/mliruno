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
pub trait PromotableAliaserInterface<'a>: Op<'a> {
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
    fn get_promotable_slot_aliases<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>) -> Vec<MemorySlot<'a>>;
}
