use super::*;

#[mlir::op(
    "transform.structured.convert_conv2d_to_img2col",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(img2col_tensor), TransformHandleTypeInterface(transformed))
)]
pub struct ConvertConv2DToImg2ColOp {
    pub target: ValueId,
    pub img2col_tensor: Type<'static>,
    pub transformed: Type<'static>,
}
