use super::*;

#[mlir::op(
    "transform.apply_licm",
    format = "`to` $target attr-dict `:` type($target)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct ApplyLoopInvariantCodeMotionOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
