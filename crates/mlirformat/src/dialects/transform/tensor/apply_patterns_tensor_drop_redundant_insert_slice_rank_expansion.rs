use super::*;

#[mlir::op(
    "transform.apply_patterns.tensor.drop_redundant_insert_slice_rank_expansion",
    format = "attr-dict"
)]
pub struct ApplyDropRedundantInsertSliceRankExpansionPatternsOp {

}
