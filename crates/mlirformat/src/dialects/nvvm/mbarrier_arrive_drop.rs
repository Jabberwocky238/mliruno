use super::*;

/// MBarrier Arrive-Drop Operation
#[mlir::op(
    "nvvm.mbarrier.arrive_drop",
    format = "$addr (`,` $count^)? attr-dict `:` type($addr) (`->` type($res)^)?",
    traits(BoolAttr(relaxed), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(addr), I32(count), I64(res), MBarrierArrive(addr, scope, res))
)]
pub struct MBarrierArriveDropOp {
    pub addr: ValueId,
    #[dtype(is = i32)]
    pub count: Option<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'static>>,
    pub res: Option<Type<'static>>,
}
