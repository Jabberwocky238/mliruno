//! `NormalFormCheckedOpInterface`

use super::*;

/// Interface for operations that satisfy normal forms. Such an operation
/// declares a list of normal forms it satisfies and the interface-level
/// verifier ensures this is the case by calling the corresponding checkers from
/// the normal form interfaces.
///
pub trait NormalFormCheckedOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the list of normal forms the operation satisfies.
    fn get_checked_normal_forms(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Attribute<'a>>;
}

impl<C: Context> Interface for dyn NormalFormCheckedOpInterface<'static, C> {
    type Dyn<'a> = dyn NormalFormCheckedOpInterface<'a, C> + 'a;
}
