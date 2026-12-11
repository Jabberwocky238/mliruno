use super::*;

/// MBarrier Arrive No-Complete Operation
#[mlir::op(
    "nvvm.mbarrier.arrive.nocomplete",
    format = "$addr `,` $count attr-dict `:` type(operands) `->` type($res)"
)]
pub struct MBarrierArriveNocompleteOp {
    pub addr: ValueId,
    pub count: ValueId,
    pub res: Type<'static>,
}
