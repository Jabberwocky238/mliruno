use super::*;

#[mlir::op(
    "rocdl.s.get.named.barrier.state",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<3>(ptr), I32(res))
)]
pub struct GetNamedBarrierStateOp {
    pub ptr: ValueId,
    pub res: Type<'static>,
}
