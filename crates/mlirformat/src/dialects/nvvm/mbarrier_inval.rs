use super::*;

/// MBarrier Invalidation Operation
#[mlir::op(
    "nvvm.mbarrier.inval",
    format = "$addr attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr))
)]
pub struct MBarrierInvalOp {
    pub addr: ValueId,
}
