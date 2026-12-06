use super::*;

#[mlir::op(
    "transform.structured.hoist_redundant_vector_transfers",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct HoistRedundantVectorTransfersOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr]
    pub verify_non_zero_trip: bool,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
