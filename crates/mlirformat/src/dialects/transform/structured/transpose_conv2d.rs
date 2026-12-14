use super::*;

#[mlir::op(
    "transform.structured.transpose_conv2d",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct TransposeConv2DOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
