use super::*;

#[mlir::op(
    "transform.structured.flatten_elementwise",
    format = "$target attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct FlattenElementwiseLinalgOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
