use super::*;

#[mlir::op(
    "transform.structured.decompose",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct DecomposeOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
