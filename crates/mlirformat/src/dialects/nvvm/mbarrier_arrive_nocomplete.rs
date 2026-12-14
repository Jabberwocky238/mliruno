use super::*;

/// MBarrier Arrive No-Complete Operation
#[mlir::op(
    "nvvm.mbarrier.arrive.nocomplete",
    format = "$addr `,` $count attr-dict `:` type(operands) `->` type($res)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr), I32(count), I64(res))
)]
pub struct MBarrierArriveNocompleteOp {
    pub addr: ValueId,
    pub count: ValueId,
    pub res: Type<'static>,
}
