use super::*;

#[mlir::op(
    "transform.nvgpu.rewrite_matmul_as_mma_sync",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct RewriteMatmulAsMmaSyncOp {
    pub target: ValueId,
}
