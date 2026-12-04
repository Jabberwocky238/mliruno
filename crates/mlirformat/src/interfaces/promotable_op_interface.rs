//! `PromotableOpInterface`

use super::*;

/// Describes an operation that can be transformed or deleted so it no longer
/// uses a provided value (blocking use), in case this would allow the promotion
/// of a memory slot.
///
pub trait PromotableOpInterface<'a>: Op<'a> {
    /// Indicates whether the promoted operation needs to visit the SSA values
    /// that replace the memory slot.
    ///
    /// If true, `visitReplacedValues` will be called once for this operation
    /// after all reaching definitions have been computed but before any
    /// blocking uses are removed.
    ///
    /// This should only return true if the intended transformation applies
    /// to all replaced values. Replaced values must not be deleted.
    ///
    fn requires_replaced_values<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;
}
