//! `AllocationOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Bufferization/IR/AllocationOpInterface.td` defines it.

/// This interface provides general allocation-related methods that are
/// designed for allocation operations. For example, it offers the ability to
/// construct associated deallocation and clone operations that are compatible
/// with the current allocation operation.
///
pub trait AllocationOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Builds a deallocation operation using the provided builder and the
    /// current allocation value (which refers to the current Op implementing
    /// this interface). The allocation value is a result of the current
    /// operation implementing this interface. If there is no compatible
    /// deallocation operation, this method can return ::std::nullopt.
    ///
    fn build_dealloc(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, alloc: ValueId) -> Option<OpId>;

    /// Builds a clone operation using the provided builder and the current
    /// allocation value (which refers to the current Op implementing this
    /// interface). The allocation value is a result of the current operation
    /// implementing this interface. If there is no compatible clone operation,
    /// this method can return ::std::nullopt.
    ///
    fn build_clone(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, alloc: ValueId) -> Option<ValueId>;

    /// Returns the kind of hoisting supported for the buffer allocated by this
    /// operation.
    ///
    fn get_hoisting_kind(&self, cx: &C::Ir<'a>, op: OpId) -> HoistingKind;

    /// Builds a stack allocation operation using the provided builder and the
    /// current allocation value (which refers to the current Op implementing this
    /// interface). The allocation value is a result of the current
    /// operation implementing this interface. If there is no compatible
    /// stack allocation operation, this method can return ::std::nullopt.
    ///
    fn build_promoted_alloc(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, alloc: ValueId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn AllocationOpInterface<'static, C> {
    type Dyn<'a> = dyn AllocationOpInterface<'a, C> + 'a;
}
