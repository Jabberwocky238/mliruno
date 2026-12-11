use super::*;

/// MBarrier Arrive-Drop No-Complete Operation
#[mlir::op(
    "nvvm.mbarrier.arrive_drop.nocomplete",
    format = "$addr `,` $count attr-dict `:` type(operands) `->` type($res)"
)]
pub struct MBarrierArriveDropNocompleteOp {
    pub addr: ValueId,
    pub count: ValueId,
    pub res: Type<'static>,
}
