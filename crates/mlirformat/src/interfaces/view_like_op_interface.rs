//! `ViewLikeOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ViewLikeInterface.td` defines it.

/// A view-like operation "views" a buffer in a potentially different way. It
/// takes in a (view of) buffer (and potentially some other operands) and returns
/// another view of buffer.
///
pub trait ViewLikeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the source buffer from which the view is created.
    fn get_view_source(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the buffer which the view created.
    fn get_view_dest(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;
}

impl<C: Context> Interface for dyn ViewLikeOpInterface<'static, C> {
    type Dyn<'a> = dyn ViewLikeOpInterface<'a, C> + 'a;
}
