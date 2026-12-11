use super::*;

/// MBarrier Potentially-Blocking Try Wait with Phase Parity
#[mlir::op(
    "nvvm.mbarrier.try_wait.parity",
    format = "$addr `,` $phase `,` $ticks attr-dict `:` type(operands)"
)]
pub struct MBarrierTryWaitParityOp {
    pub addr: ValueId,
    pub phase: ValueId,
    pub ticks: ValueId,
}
