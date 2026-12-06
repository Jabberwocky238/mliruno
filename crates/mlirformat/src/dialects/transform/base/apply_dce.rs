use super::*;

#[mlir::op(
    "transform.apply_dce",
    format = "`to` $target attr-dict `:` type($target)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct ApplyDeadCodeEliminationOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
