//! `ConditionallySpeculatable`

use super::*;

/// An interface used to query information about the speculability of an
/// operation.
///
pub trait ConditionallySpeculatable<'a>: Op<'a> {
    /// Returns value indicating whether the specific operation in question can
    /// be speculatively executed.  Please see the documentation on the
    /// Speculatability enum to know how to interpret the return value.
    ///
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Speculatability;
}
