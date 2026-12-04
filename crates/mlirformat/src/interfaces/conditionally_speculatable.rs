//! `ConditionallySpeculatable`

use super::*;

/// An interface used to query information about the speculability of an
/// operation.
///
pub trait ConditionallySpeculatable<'a, C: Context>: OpInterface<'a> {
    /// Returns value indicating whether the specific operation in question can
    /// be speculatively executed.  Please see the documentation on the
    /// Speculatability enum to know how to interpret the return value.
    ///
    fn get_speculatability(&self, cx: &C::Ir<'a>, op: OpId) -> Speculatability;
}

impl<C: Context> Interface for dyn ConditionallySpeculatable<'static, C> {
    type Dyn<'a> = dyn ConditionallySpeculatable<'a, C> + 'a;
}
