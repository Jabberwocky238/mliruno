use super::*;

#[mlir::op(
    "transform.apply_patterns.memref.expand_strided_metadata",
    format = "attr-dict"
)]
pub struct ApplyExpandStridedMetadataPatternsOp {

}
