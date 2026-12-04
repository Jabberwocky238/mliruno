//! `MemorySpaceCastConsumerOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/MemOpInterfaces.td` defines it.

/// An interface for operations that can consume memory-space cast-like
/// operations.
///
/// This interface can be used to bubble-down memory-space cast operations,
/// see the `bubble-down-memory-space-casts` pass for an example.
///
pub trait MemorySpaceCastConsumerOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Attempt to bubble-down the incoming cast-like operands. On success
    /// returns a `std::optional<SmallVector<Value>>`, otherwise it returns
    /// failure. If the optional is `std::nullopt` then the cast was performed
    /// in place, otherwise the method returns a list of replacement values.
    /// If new results are produced, these must be compatible with the original
    /// operation results.
    ///
    /// If the operation was not modified in place, then the interface
    /// guarantees it is valid to erase the original operation.
    /// If the operation was modified in place, then the interface must
    /// guarantee no operations were created by the method, and that no further
    /// IR modification is necessary.
    ///
    /// Any implementations of this method must not erase/replace the original
    /// operation, instead it is the caller responsibility to erase or replace
    /// the op with the results provided by the method.
    ///
    /// Finally, any implementations of this method have to guarantee that the
    /// IR remains valid at all times.
    ///
    fn bubble_down_casts(&self, rw: &mut C::Builder<'_, 'a>, op: OpId) -> Result<Option<Vec<ValueId>>, Error>;
}

impl<C: Context> Interface for dyn MemorySpaceCastConsumerOpInterface<'static, C> {
    type Dyn<'a> = dyn MemorySpaceCastConsumerOpInterface<'a, C> + 'a;
}
