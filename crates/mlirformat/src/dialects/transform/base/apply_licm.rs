use super::*;

#[mlir::op(
    "transform.apply_licm",
    format = "`to` $target attr-dict `:` type($target)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct ApplyLoopInvariantCodeMotionOp {
    pub target: ValueId,
}
