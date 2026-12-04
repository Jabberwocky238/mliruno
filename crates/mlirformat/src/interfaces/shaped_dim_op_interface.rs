//! `ShapedDimOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ShapedOpInterfaces.td` defines it.

/// An interface for ops that return the dimension of a shaped value (such as a
/// tensor or a memref).  It provides access to the source shaped value and to
/// the dimension.
///
pub trait ShapedDimOpInterface<'a>: Op<'a> {
    /// Return the shaped value operand. This is the value that the dimension
    /// is taken from.
    ///
    fn get_shaped_value<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Return the dimension operand. This can be a constant or an SSA value.
    ///
    fn get_dimension<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Ofr;
}
