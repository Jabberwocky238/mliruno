use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.decompose_pad",
    format = "attr-dict"
)]
pub struct ApplyDecomposeTensorPadPatternsOp {

}
