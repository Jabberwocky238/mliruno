use super::*;

#[mlir::op(
    "transform.nvgpu.create_async_groups",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct CreateAsyncGroupsOp {
    pub target: ValueId,
    #[attr]
    pub bypass_l1: bool,
    pub result: Type<'static>,
}
