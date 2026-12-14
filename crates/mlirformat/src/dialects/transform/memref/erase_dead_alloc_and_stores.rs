use super::*;

#[mlir::op(
    "transform.memref.erase_dead_alloc_and_stores",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct MemRefEraseDeadAllocAndStoresOp {
    pub target: ValueId,
}
