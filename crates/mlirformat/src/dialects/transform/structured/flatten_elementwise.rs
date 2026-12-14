use super::*;

#[mlir::op(
    "transform.structured.flatten_elementwise",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct FlattenElementwiseLinalgOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
