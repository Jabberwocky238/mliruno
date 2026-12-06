use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.decompose_pack_unpack",
    format = "attr-dict"
)]
pub struct ApplyDecomposeTensorPackUnpackPatternsOp {

}
