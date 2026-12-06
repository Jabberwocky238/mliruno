use super::*;

#[mlir::op(
    "transform.structured.rewrite_in_destination_passing_style",
    format = "$target attr-dict `:` functional-type($target, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct RewriteInDestinationPassingStyleOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
