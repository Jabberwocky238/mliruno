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
pub trait MemorySpaceCastOpInterface<'a>: Op<'a> {
    /// Returns the source ptr-like value.
    ///
    fn get_source_ptr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Returns the target ptr-like value.
    ///
    fn get_target_ptr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Returns whether the memory space cast specified by `tgt` and `src`
    /// is supported.
    ///
    fn is_valid_memory_space_cast<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, tgt: Type<'a>, src: Type<'a>) -> bool;

    /// Returns whether the source pointer of the memory-space cast can be used
    /// by the `MemorySpaceCastConsumerOpInterface::bubbleDownCasts` method to
    /// promote the source pointer and bubble down the cast.
    ///
    /// For example, a cast operation might decide that all casts to the generic
    /// memory-space can be promoted.
    ///
    fn is_source_promotable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;
}
