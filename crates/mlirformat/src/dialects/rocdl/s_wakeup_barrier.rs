use super::*;

#[mlir::op(
    "rocdl.s.wakeup.barrier",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_PointerInAddressSpace<3>(ptr))
)]
pub struct WakeupBarrierOp {
    pub ptr: ValueId,
}
