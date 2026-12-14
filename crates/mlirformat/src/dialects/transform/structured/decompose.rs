use super::*;

#[mlir::op(
    "transform.structured.decompose",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct DecomposeOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
