use super::*;

#[mlir::op(
    "transform.structured.transpose_conv2d",
    format = "$target attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct TransposeConv2DOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
