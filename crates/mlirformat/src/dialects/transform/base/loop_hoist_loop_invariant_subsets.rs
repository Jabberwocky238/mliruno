use super::*;

#[mlir::op(
    "transform.loop.hoist_loop_invariant_subsets",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct HoistLoopInvariantSubsetsOp {
    pub target: ValueId,
}
