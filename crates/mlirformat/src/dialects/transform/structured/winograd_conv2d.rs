use super::*;

#[mlir::op(
    "transform.structured.winograd_conv2d",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct WinogradConv2DOp {
    pub target: ValueId,
    pub fmr: WinogradConv2DFmr,
    pub transformed: Type<'static>,
}
