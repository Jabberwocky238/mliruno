//! `MemorySpaceCastOpInterface`

use super::*;

/// An interface for operations that perform memory-space casts. This
/// interface assumes that the cast operation is `pure`.
///
/// These operations expect to have a well-defined ptr-like operand, and
/// a well-defined target ptr-like result.
///
/// This interface also allows to determine whether a cast can be bubbled-down
/// by the `MemorySpaceCastConsumerOpInterface`, allowing control over which
/// casts can be bubbled-down or not.
///
pub trait MemorySpaceCastOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the source ptr-like value.
    ///
    fn get_source_ptr(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the target ptr-like value.
    ///
    fn get_target_ptr(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns whether the memory space cast specified by `tgt` and `src`
    /// is supported.
    ///
    fn is_valid_memory_space_cast(&self, cx: &C::Ir<'a>, op: OpId, tgt: Type<'a>, src: Type<'a>) -> bool;

    /// Clones the memory space cast op with the given source and target type.
    ///
    fn clone_memory_space_cast_op(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, tgt: Type<'a>, src: ValueId) -> OpId;

    /// Returns whether the source pointer of the memory-space cast can be used
    /// by the `MemorySpaceCastConsumerOpInterface::bubbleDownCasts` method to
    /// promote the source pointer and bubble down the cast.
    ///
    /// For example, a cast operation might decide that all casts to the generic
    /// memory-space can be promoted.
    ///
    fn is_source_promotable(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn MemorySpaceCastOpInterface<'static, C> {
    type Dyn<'a> = dyn MemorySpaceCastOpInterface<'a, C> + 'a;
}
