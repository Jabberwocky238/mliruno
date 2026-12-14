use super::*;

#[mlir::op(
    "transform.structured.hoist_redundant_vector_transfers",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct HoistRedundantVectorTransfersOp {
    pub target: ValueId,
    pub verify_non_zero_trip: bool,
    pub transformed: Type<'static>,
}
