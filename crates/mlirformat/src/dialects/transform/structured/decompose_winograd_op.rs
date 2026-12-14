use super::*;

#[mlir::op(
    "transform.structured.decompose_winograd_op",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct DecomposeWinogradOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
