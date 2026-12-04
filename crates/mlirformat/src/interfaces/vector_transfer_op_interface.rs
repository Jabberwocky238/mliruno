//! `VectorTransferOpInterface`

use super::*;

/// Encodes properties of a `vector.transfer_read` or `vector.transfer_write`
/// operation. Vector transfer ops have:
///
/// - A shaped value that the op reads from/writes to: a memref or a tensor.
/// - A vector, either as a result or as an operand.
/// - Indices that describe where the transfer from/to the shaped value starts.
/// - An optional mask.
/// - An optional in_bounds array to indicate transfer dimensions that are
///   guaranteed to be in-bounds.
/// - A permutation map to indicate transposes and broadcasts.
///
/// The "vector rank" is the rank of the vector type. E.g.:
/// ```text
/// // Transfer with shaped value rank 2 and vector (transfer) rank 1.
/// %0 = vector.transfer_read %arg0[%c3, %c3], %f0
///     {permutation_map = affine_map<(d0, d1) -> (d0)>}
///     : memref<?x?xf32>, vector<128xf32>
/// ```
///
/// The "vector transfer rank" is the number of dimensions that participate in
/// the transfer and broadcasts, and matches the number of results in the
/// permutation map. In most cases, the vector rank matches the vector transfer
/// rank; the only exception is when a vector is flattened as part of the
/// transfer (see `getPermutationMap`).
///
pub trait VectorTransferOpInterface<'a>: Op<'a> {
    /// Return the `in_bounds` attribute name.
    ///
    fn get_in_bounds_attr_name<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;

    /// Return the `permutation_map` attribute name.
    ///
    fn get_permutation_map_attr_name<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;

    /// Return the optional in_bounds attribute that specifies for each vector
    /// dimension whether it is in-bounds or not. (Broadcast dimensions are
    /// always in-bounds).
    ///
    fn get_in_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a>;

    /// Return the memref or ranked tensor operand that this operation operates
    /// on. In case of a "read" operation, that's the source from which the
    /// operation reads. In case of a "write" operation, that's the destination
    /// into which the operation writes.
    /// TODO: Change name of operand, which is not accurate for xfer_write.
    ///
    fn get_base<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Return the vector that this operation operates on. In case of a "read",
    /// that's the vector OpResult. In case of a "write", that's the vector
    /// operand value that is written by the op.
    ///
    fn get_vector<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Return the type of the vector that this operation operates on.
    ///
    fn get_vector_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Type<'a>;

    /// Return the indices that specify the starting offsets into the source
    /// operand. The starting offsets are guaranteed to be in-bounds except
    /// when the transfer operation is masked or the `in_bounds` array doesn't
    /// specify that that dimension is not necessarily in bounds. It is undefinied
    /// behavior if these guarantees are violated.
    ///
    fn get_indices<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the permutation map that describes the mapping of vector
    /// dimensions to source dimensions, as well as broadcast dimensions.
    ///
    /// The permutation result has one result per vector transfer dimension.
    /// Each result is either a dim expression, indicating the corresponding
    /// dimension in the source operand, or a constant "0" expression,
    /// indicating a broadcast dimension.
    ///
    /// Note: Nested vector dimensions that are flattened by this op are not
    /// accounted for in the permutation map. E.g.:
    /// ```text
    /// // Vector type has rank 4, but permutation map has only 2 results. That
    /// // is because there are only 2 transfer dimensions.
    /// %0 = vector.transfer_read %arg1[%c3, %c3], %vf0
    ///     {permutation_map = affine_map<(d0, d1) -> (d0, d1)>}
    ///     : memref<?x?xvector<4x3xf32>>, vector<1x1x4x3xf32>
    /// ```
    ///
    fn get_permutation_map<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> AffineMap;

    /// Return the mask operand if the op has a mask. Otherwise, return an
    /// empty value.
    ///
    fn get_mask<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<ValueId>;

    /// Returns whether replacing the base operand with a shaped value of
    /// `newBaseType` and updating the permutation map according to
    /// `newPermutationMap`, where the replacement would adhere to the
    /// conditions specified by `updateStartingPosition`, passes any additional
    /// op-specific constraints.
    ///
    fn may_update_starting_position<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, new_base_type: Type<'a>, new_permutation_map: AffineMap) -> Result<(), Error>;
}
