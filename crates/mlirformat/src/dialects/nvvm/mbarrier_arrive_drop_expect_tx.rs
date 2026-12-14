use super::*;

/// MBarrier arrive_drop with expected transaction count
#[mlir::op(
    "nvvm.mbarrier.arrive_drop.expect_tx",
    format = "$addr `,` $txcount attr-dict `:` type(operands) (`->` type($res)^)?",
    traits(BoolAttr(relaxed), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(addr), I32(txcount), I64(res), MBarrierArrive(addr, scope, res))
)]
pub struct MBarrierArriveDropExpectTxOp {
    pub addr: ValueId,
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'static>>,
    pub res: Option<Type<'static>>,
}
