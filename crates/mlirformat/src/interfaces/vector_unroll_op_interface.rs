//! `VectorUnrollOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/VectorInterfaces.td` defines it.

/// Encodes properties of an operation on vectors that can be unrolled.
///
pub trait VectorUnrollOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the shape ratio of unrolling to the target vector shape
    /// `targetShape`. Return `std::nullopt` if the op cannot be unrolled to the
    /// target vector shape.
    ///
    fn get_shape_for_unroll(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<i64>>;
}

impl<C: Context> Interface for dyn VectorUnrollOpInterface<'static, C> {
    type Dyn<'a> = dyn VectorUnrollOpInterface<'a, C> + 'a;
}
