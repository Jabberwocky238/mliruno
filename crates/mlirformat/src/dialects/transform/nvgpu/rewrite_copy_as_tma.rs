use super::*;

#[mlir::op(
    "transform.nvgpu.rewrite_copy_as_tma",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct RewriteCopyAsTmaOp {
    pub target: ValueId,
}
