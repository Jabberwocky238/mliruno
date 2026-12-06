use super::*;

#[mlir::op(
    "transform.apply_patterns.tensor.decompose_concat",
    format = "attr-dict"
)]
pub struct ApplyDecomposeTensorConcatPatternsOp {

}
