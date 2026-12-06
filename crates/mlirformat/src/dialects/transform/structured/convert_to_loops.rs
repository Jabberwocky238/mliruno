use super::*;

#[mlir::op(
    "transform.structured.convert_to_loops",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait)
)]
pub struct ConvertToLoopsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub result: Type<'static>,
}
