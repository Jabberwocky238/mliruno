use super::*;

#[mlir::op(
    "transform.structured.decompose_winograd_op",
    format = "$target attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct DecomposeWinogradOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
