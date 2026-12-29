use super::*;

/// MBarrier complete-tx Operation
#[mlir::op(
    "nvvm.mbarrier.complete_tx",
    format = "$addr `,` $txcount attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(addr), I32(txcount), MBarrierScope(addr, scope))
)]
pub struct MBarrierCompleteTxOp {
    pub addr: ValueId,
    pub txcount: ValueId,
    #[attr(default = "cta")]
    pub scope: Option<MemScopeKind>,
}
