use super::*;

#[mlir::op(
    "transform.nvgpu.rewrite_matmul_as_mma_sync",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct RewriteMatmulAsMmaSyncOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
