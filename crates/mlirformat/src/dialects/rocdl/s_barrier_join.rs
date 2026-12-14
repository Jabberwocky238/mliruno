use super::*;

#[mlir::op(
    "rocdl.s.barrier.join",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_PointerInAddressSpace<3>(ptr))
)]
pub struct BarrierJoinOp {
    pub ptr: ValueId,
}
