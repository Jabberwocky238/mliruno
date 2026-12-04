//! `NormalFormCheckedOpInterface`

use super::*;

/// Interface for operations that satisfy normal forms. Such an operation
/// declares a list of normal forms it satisfies and the interface-level
/// verifier ensures this is the case by calling the corresponding checkers from
/// the normal form interfaces.
///
pub trait NormalFormCheckedOpInterface<'a>: Op<'a> {
    /// Returns the list of normal forms the operation satisfies.
    fn get_checked_normal_forms<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Attribute<'a>>;
}
