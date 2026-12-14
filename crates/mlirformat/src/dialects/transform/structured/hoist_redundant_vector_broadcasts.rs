use super::*;

#[mlir::op(
    "transform.structured.hoist_redundant_vector_broadcasts",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct HoistRedundantVectorBroadcastsOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
