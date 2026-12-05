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

/// What looks at an op of `ViewLikeOpInterface`, whichever op it is (the enum layer's dispatch, by `match`:
/// [`ViewLikeOpInterfaceOps`])
pub trait ViewLikeOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: ViewLikeOpInterface<'a>>(self, op: &T) -> Self::Out;
}

/// `ViewLikeOpInterface` on an op set: the visitor on the op when its op implements the interface
/// (`#[mlir::dialect]` and `#[mlir::registry]` write it from the dialects' `interfaces = [..]`)
pub trait ViewLikeOpInterfaceOps<'a> {
    fn visit_view_like_op_interface<V: ViewLikeOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// The source of view `op` (`getViewSource`); `None` when `op` is not a view
pub fn view_source<'a, O: crate::Registry<'a> + ViewLikeOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<ValueId> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> ViewLikeOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = ValueId;
        fn visit<T: ViewLikeOpInterface<'a>>(self, x: &T) -> ValueId {
            x.get_view_source(self.0, self.1)
        }
    }
    ssa.op(op).visit_view_like_op_interface(Get(ssa, op))
}
