use super::*;

#[mlir::op(
    "transform.nvgpu.create_async_groups",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result))
)]
pub struct CreateAsyncGroupsOp {
    pub target: ValueId,
    pub bypass_l1: bool,
    pub result: Type<'static>,
}
