//! `AllocationOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Bufferization/IR/AllocationOpInterface.td` defines it.

/// This interface provides general allocation-related methods that are
/// designed for allocation operations. For example, it offers the ability to
/// construct associated deallocation and clone operations that are compatible
/// with the current allocation operation.
///
pub trait AllocationOpInterface<'a>: Op<'a> {
    /// Returns the kind of hoisting supported for the buffer allocated by this
    /// operation.
    ///
    fn get_hoisting_kind<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> HoistingKind;
}
