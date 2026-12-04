//! `PartialReductionOpInterface`

use super::*;

/// Interface for allowing operations to expose information needed to
/// tile reductions using partial reduction followed by merge. This
/// extends the `TilingInterface` to allow splitting a reduction
/// dimension into a parallel dimension and reduction dimension.
/// The materialized inter-tile loop could either be the reduction dimension
/// (i.e. `ReductionTilingStrategy::PartialReductionOuterReduction`) or
/// the parallel dimension (i.e
/// `ReductionTilingStrategy::PartialReductionOuterReduction`).
///
pub trait PartialReductionOpInterface<'a, C: Context>: OpInterface<'a> + TilingInterface<'a, C> {
    /// Method to generate a tensor initalized with the identity value of the
    /// reduction operator. The tensor shape is equal to operation result
    /// shape with new dimension for each non zero tile size.
    ///
    fn generate_initial_tensor_for_partial_reduction(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, tile_sizes: &[Ofr], reduction_dims: &[u32]) -> Result<Vec<ValueId>, Error>;

    /// Method to generate a tiled version of the operation where the tiled
    /// reduction dimension are converted to parallel dimensions with a size
    /// less or equal to the tile size. This is meant to be used with
    /// `mergeReductions` method which will combine the partial reductions.
    /// The method receives the `offset` and `sizes` for all iteration space
    /// dimensions, as well as the iteration number of the tiled reduction
    /// dimensions (which is the induction variable of the inter-tile loop
    /// for the reduction dimension divided by the step of the loop) in
    /// `splitReductionIvs`.
    ///
    fn tile_to_partial_reduction(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, tiling_strategy: ReductionTilingStrategy, init: &[ValueId], offsets: &[Ofr], sizes: &[Ofr], reduction_dims: &[u32], split_reduction_ivs: &[Ofr]) -> Result<TilingResult, Error>;

    /// Method to merge partial reductions for an operation that has been
    /// tiled along the reduction dimensions. This will only apply the
    /// reduction the operation.
    ///
    fn merge_reductions(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, partial_reduce: &[ValueId], reduction_dims: &[u32]) -> Result<MergeResult, Error>;

    /// Method to return the position of the partial result tile computed by
    /// the tiled operation. This is same as
    /// TilingInterface:::getResultTilePosition, but determines the result
    /// tile position for partial reduction.
    /// The method receives the `offset` and `sizes` for all iteration space
    /// dimensions, as well as the iteration number of the tiled reduction
    /// dimensions (which is the induction variable of the inter-tile loop
    /// for the reduction dimension divided by the tile size specified) in
    /// `splitReductionIvs`.
    ///
    fn get_partial_result_tile_position(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_number: u32, tiling_strategy: ReductionTilingStrategy, offsets: &[Ofr], sizes: &[Ofr], reduction_dims: &[u32], split_reduction_ivs: &[Ofr]) -> Result<(Vec<Ofr>, Vec<Ofr>), Error>;
}

impl<C: Context> Interface for dyn PartialReductionOpInterface<'static, C> {
    type Dyn<'a> = dyn PartialReductionOpInterface<'a, C> + 'a;
}
