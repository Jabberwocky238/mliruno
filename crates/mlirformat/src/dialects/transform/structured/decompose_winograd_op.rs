use super::*;

#[mlir::op(
    "transform.structured.decompose_winograd_op",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct DecomposeWinogradOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
