//! `IndexingMapOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/IndexingMapOpInterface.td` defines it.

/// Interface for operations that connect an iteration domain to operands via
/// affine maps. Provides methods to access indexing maps between iteration
/// domain and operand index spaces.
///
pub trait IndexingMapOpInterface<'a>: Op<'a> {
    /// Return the indexing maps attribute within the current operation.
    ///
    fn get_indexing_maps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a>;

    /// Return the indexing maps within the current operation.
    ///
    fn get_indexing_maps_array<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<AffineMap>;

    /// Return the input or output indexing map for `opOperand`.
    ///
    fn get_matching_indexing_map<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, op_operand: Operand) -> AffineMap;

    /// Hook to provide a custom AffineMap used to compute all the operand
    /// subshapes given loop bounds. This is used to answer the question: "given
    /// an iteration space over the codomain, what are the subshapes of the
    /// operands involved in the computation".
    /// The default behavior is to just concatenate all the indexing maps.
    /// A custom AffineMap allows providing a map that can be used to
    /// compute subshapes even in cases where the concatenation of indexing maps
    /// (i.e. the data traversal order) is not a simple permutation of the loop
    /// traversal order. It is then possible to define ops with skewed data
    /// traversal order for which we can still easily compute hyperrectangular
    /// loop bounds and subviews.
    ///
    fn get_loops_to_shapes_map<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> AffineMap;

    /// Hook to provide a custom AffineMap used to construct the
    /// hyperrectangular loop iteration space given all the operand subshapes.
    /// This is used to answer the question:
    /// "Given a list of operand ranges, what is the subportion of the iteration
    /// space involved in the computation".
    /// This is the inverse problem of `getLoopsToShapesMap`.
    /// Return the empty AffineMap when such an AffineMap cannot be constructed.
    /// The default behavior is based on a very simple inference procedure that
    /// only works with permutation affine maps.
    /// A more advanced Tensor-Comprehension like inference is possible but has
    /// proven to be ambiguous in unfavorable case.
    /// A safer and more robust alternative is to allow each op to define
    /// its own AffineMap.
    ///
    fn get_shapes_to_loops_map<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> AffineMap;

    /// Returns the static shape of the underlying operand (note this is
    /// op-specific behavior).
    /// Returns ShapedType::kDynamic for non-statically-known loop ranges.
    ///
    fn get_static_operand_shape<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, op_operand: Operand) -> Vec<i64>;

    /// Returns loop ranges by composing `getShapesToLoopsMap()` with the
    /// flattened list of operand shapes.
    /// Returns ShapedType::kDynamic for non-statically-known loop ranges.
    ///
    fn get_static_loop_ranges<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;
}
