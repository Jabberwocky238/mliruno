//! `ReifyRankedShapedTypeOpInterface`

use super::*;

/// Interface to compute the shape of the result of an operation when
/// the result is a ranked shape type, i.e. `RankedTensorType` or
/// `MemRefType`.
///
pub trait ReifyRankedShapedTypeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Reify the shapes of all the result of an operation (typically in terms
    /// of the shape of its operands).
    ///
    /// `reifiedReturnShapes` is populated with one vector per op result. Each
    /// of those vectors contains an OpFoldResult for each dimension of the
    /// shaped type. The given builder may be used to insert ops that compute
    /// result shapes.
    ///
    /// If the shape of a particular result cannot be computed it in terms of
    /// its operands it must be left empty. If any dimension of the result cannot
    /// be computed it must be set to OpFoldResult().
    ///
    fn reify_result_shapes(&self, rw: &mut C::Builder<'_, 'a>, op: OpId) -> Result<Vec<Vec<Ofr>>, Error>;

    /// Reify the shape of a single result of an operation (typically in terms
    /// of the shape of its operands).
    ///
    /// Returns the shape of a single result of the operation as a
    /// `SmallVector<OpFoldResult>`, one per dimension of the shaped type. The
    /// given builder may be used to insert ops that compute result shapes.
    ///
    /// If any dimension of the result cannot be computed it must be set to
    /// OpFoldResult().
    ///
    fn reify_shape_of_result(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_index: i32) -> Result<Vec<Ofr>, Error>;

    /// Reify the shape of a dimension of a given result of an operation
    /// (typically in terms of the shape of its operands).
    ///
    /// Returns the shape of a specific dimension of a result of the operation as
    /// an OpFoldResult. The given builder may be used to insert ops that compute
    /// the shapes.
    ///
    /// If the dimension of the result cannot be computed the method must return
    /// `failure()`.
    ///
    fn reify_dim_of_result(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_index: i32, dim: i32) -> Result<Ofr, Error>;
}

impl<C: Context> Interface for dyn ReifyRankedShapedTypeOpInterface<'static, C> {
    type Dyn<'a> = dyn ReifyRankedShapedTypeOpInterface<'a, C> + 'a;
}
