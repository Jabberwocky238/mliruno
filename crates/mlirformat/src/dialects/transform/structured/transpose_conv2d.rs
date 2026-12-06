use super::*;

#[mlir::op(
    "transform.structured.transpose_conv2d",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct TransposeConv2DOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
