use super::*;

/// MBarrier Potentially-Blocking Try Wait with Phase Parity
#[mlir::op(
    "nvvm.mbarrier.try_wait.parity",
    format = "$addr `,` $phase `,` $ticks attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr), I32(phase, ticks))
)]
pub struct MBarrierTryWaitParityOp {
    pub addr: ValueId,
    pub phase: ValueId,
    pub ticks: ValueId,
}
