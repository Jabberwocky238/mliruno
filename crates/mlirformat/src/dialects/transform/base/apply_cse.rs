use super::*;

#[mlir::op(
    "transform.apply_cse",
    format = "`to` $target attr-dict `:` type($target)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct ApplyCommonSubexpressionEliminationOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
