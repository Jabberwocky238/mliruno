use super::*;

/// NVVM Dialect Op for cp.async.mbarrier.arrive
#[mlir::op(
    "nvvm.cp.async.mbarrier.arrive",
    format = "$addr attr-dict `:` type(operands)"
)]
pub struct CpAsyncMBarrierArriveOp {
    pub addr: ValueId,
    #[attr(default = "false")]
    pub noinc: Option<Attribute<'static>>,
}
