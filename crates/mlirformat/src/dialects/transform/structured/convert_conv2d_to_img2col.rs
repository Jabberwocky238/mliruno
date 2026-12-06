use super::*;

#[mlir::op(
    "transform.structured.convert_conv2d_to_img2col",
    format = "$target attr-dict `:` functional-type($target, results)",
    results(img2col_tensor, transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct ConvertConv2DToImg2ColOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub img2col_tensor: Type<'static>,
    pub transformed: Type<'static>,
}
