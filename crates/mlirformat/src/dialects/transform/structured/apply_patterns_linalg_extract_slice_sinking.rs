use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.extract_slice_sinking",
    format = "attr-dict"
)]
pub struct ApplyExtractSliceSinkingPatternsOp {

}
