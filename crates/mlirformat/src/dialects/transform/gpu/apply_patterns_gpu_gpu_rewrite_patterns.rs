use super::*;

#[mlir::op(
    "transform.apply_patterns.gpu.gpu_rewrite_patterns",
    format = "attr-dict"
)]
pub struct ApplyGPURewritePatternsOp {

}
