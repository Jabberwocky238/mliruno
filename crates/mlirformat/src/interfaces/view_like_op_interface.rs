//! `ViewLikeOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ViewLikeInterface.td` defines it.

/// A view-like operation "views" a buffer in a potentially different way. It
/// takes in a (view of) buffer (and potentially some other operands) and returns
/// another view of buffer.
///
pub trait ViewLikeOpInterface<'a>: Op<'a> {
    /// Returns the source buffer from which the view is created.
    fn get_view_source<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Returns the buffer which the view created.
    fn get_view_dest<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;
}
