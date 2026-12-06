use super::*;

#[mlir::op(
    "transform.nvgpu.create_async_groups",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(result),
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct CreateAsyncGroupsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr]
    pub bypass_l1: bool,
    pub target_ty: Type<'static>,
    pub result: Type<'static>,
}
