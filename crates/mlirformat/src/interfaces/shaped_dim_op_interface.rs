//! `ShapedDimOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ShapedOpInterfaces.td` defines it.

/// An interface for ops that return the dimension of a shaped value (such as a
/// tensor or a memref).  It provides access to the source shaped value and to
/// the dimension.
///
pub trait ShapedDimOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the shaped value operand. This is the value that the dimension
    /// is taken from.
    ///
    fn get_shaped_value(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Return the dimension operand. This can be a constant or an SSA value.
    ///
    fn get_dimension(&self, cx: &C::Ir<'a>, op: OpId) -> Ofr;
}

impl<C: Context> Interface for dyn ShapedDimOpInterface<'static, C> {
    type Dyn<'a> = dyn ShapedDimOpInterface<'a, C> + 'a;
}
