use super::*;

#[mlir::op(
    "transform.structured.winograd_conv2d",
    format = "$target attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct WinogradConv2DOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i32")]
    pub fmr: WinogradConv2DFmr,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
