//! `CallableOpInterface`

use super::*;

/// A callable operation is one who represents a potential sub-routine, and may
/// be a target for a call-like operation (those providing the CallOpInterface
/// above). These operations may be traditional functional operation
/// `func @foo(...)`, as well as function producing operations
/// `%foo = dialect.create_function(...)`. These operations may only contain a
/// single region, or subroutine.
///
pub trait CallableOpInterface<'a, C: Context>: OpInterface<'a> + ArgAndResultAttrsOpInterface<'a, C> {
    /// Returns the region on the current operation that is callable. This may
    /// return null in the case of an external callable object, e.g. an external
    /// function.
    ///
    fn get_callable_region(&self, cx: &C::Ir<'a>, op: OpId) -> Option<RegionId>;

    /// Returns the callable's argument types based exclusively on the type (to
    /// allow for this method may be called on function declarations).
    ///
    fn get_argument_types(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Type<'a>>;

    /// Returns the callable's result types based exclusively on the type (to
    /// allow for this method may be called on function declarations).
    ///
    fn get_result_types(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Type<'a>>;
}

impl<C: Context> Interface for dyn CallableOpInterface<'static, C> {
    type Dyn<'a> = dyn CallableOpInterface<'a, C> + 'a;
}
