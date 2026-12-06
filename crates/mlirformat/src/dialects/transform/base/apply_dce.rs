use super::*;

#[mlir::op(
    "transform.apply_dce",
    format = "`to` $target attr-dict `:` type($target)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct ApplyDeadCodeEliminationOp {
    pub target: ValueId,
}
