use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.multi_reduction_flattening",
    format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict"
)]
pub struct ApplyMultiReductionFlatteningPatternsOp {
    #[attr(int = "i32", default = "innerparallel")]
    pub lowering_strategy: VectorMultiReductionLowering,
}
