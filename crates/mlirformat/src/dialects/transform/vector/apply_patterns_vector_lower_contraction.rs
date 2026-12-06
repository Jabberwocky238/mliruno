use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.lower_contraction",
    format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict"
)]
pub struct ApplyLowerContractionPatternsOp {
    #[attr(default = "outerproduct")]
    pub lowering_strategy: VectorContractLowering,
}
