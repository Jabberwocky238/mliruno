use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.reorder_multi_reduction_dims",
    format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict"
)]
pub struct ApplyReorderMultiReductionPatternsOp {
    #[attr(default = "innerparallel")]
    pub lowering_strategy: VectorMultiReductionLowering,
}
