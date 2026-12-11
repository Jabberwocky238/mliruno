use super::*;

/// MBarrier Invalidation Operation
#[mlir::op(
    "nvvm.mbarrier.inval",
    format = "$addr attr-dict `:` type(operands)"
)]
pub struct MBarrierInvalOp {
    pub addr: ValueId,
}
