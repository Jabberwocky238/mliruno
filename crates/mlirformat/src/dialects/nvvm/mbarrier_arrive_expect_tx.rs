use super::*;

/// MBarrier Arrive with Expected Transaction Count
#[mlir::op(
    "nvvm.mbarrier.arrive.expect_tx",
    format = "$addr `,` $txcount (`,` `predicate` `=` $predicate^)? attr-dict `:` type(operands) (`->` type($res)^)?",
    traits(BoolAttr(relaxed), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(addr), I32(txcount), I1(predicate), I64(res), MBarrierArriveExpectTx(addr, scope, relaxed, predicate, res))
)]
pub struct MBarrierArriveExpectTxOp {
    pub addr: ValueId,
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'static>>,
    pub predicate: Option<ValueId>,
    pub res: Option<Type<'static>>,
}
