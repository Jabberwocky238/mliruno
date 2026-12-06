use super::*;

#[mlir::op(
    "transform.structured.flatten_elementwise",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct FlattenElementwiseLinalgOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
