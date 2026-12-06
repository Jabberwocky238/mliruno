use super::*;

#[mlir::op(
    "transform.memref.erase_dead_alloc_and_stores",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct MemRefEraseDeadAllocAndStoresOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
