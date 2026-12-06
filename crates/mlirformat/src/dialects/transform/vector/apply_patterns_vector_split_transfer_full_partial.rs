use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.split_transfer_full_partial",
    format = "(`split_transfer_strategy` `=` $split_transfer_strategy^)? attr-dict"
)]
pub struct ApplySplitTransferFullPartialPatternsOp {
    #[attr(default = "linalg-copy")]
    pub split_transfer_strategy: VectorTransferSplit,
}
