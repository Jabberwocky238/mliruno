use super::*;

use mlircontext::Attr;

/// NVVM Dialect Op for cp.async.mbarrier.arrive
#[mlir::op(
    "nvvm.cp.async.mbarrier.arrive",
    format = "$addr attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr))
)]
pub struct CpAsyncMBarrierArriveOp {
    pub addr: ValueId,
    #[attr(default = "false")]
    pub noinc: Option<Attr>,
}
