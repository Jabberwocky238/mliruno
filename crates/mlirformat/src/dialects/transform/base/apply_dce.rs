use super::*;

#[mlir::op(
    "transform.apply_dce",
    format = "`to` $target attr-dict `:` type($target)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct ApplyDeadCodeEliminationOp {
    pub target: ValueId,
}
