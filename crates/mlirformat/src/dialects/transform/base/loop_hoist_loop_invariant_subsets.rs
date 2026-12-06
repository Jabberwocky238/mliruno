use super::*;

#[mlir::op(
    "transform.loop.hoist_loop_invariant_subsets",
    format = "$target attr-dict `:` type($target)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct HoistLoopInvariantSubsetsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
