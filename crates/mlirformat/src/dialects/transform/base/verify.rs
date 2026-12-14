use super::*;

#[mlir::op(
    "transform.verify",
    format = "$target attr-dict `:` type($target)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct VerifyOp {
    pub target: ValueId,
}
