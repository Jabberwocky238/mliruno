use super::*;

#[mlir::op(
    "transform.structured.convert_to_loops",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result))
)]
pub struct ConvertToLoopsOp {
    pub target: ValueId,
    pub result: Type<'static>,
}
