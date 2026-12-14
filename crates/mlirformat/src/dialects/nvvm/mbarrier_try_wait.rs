use super::*;

/// MBarrier try wait on state or phase with an optional timelimit
#[mlir::op(
    "nvvm.mbarrier.try_wait",
    format = "$addr `,` $stateOrPhase (`,` $ticks^)? attr-dict `:` type(operands) `->` type($res)",
    traits(BoolAttr(relaxed), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr), AnyTypeOf<(I64, I32)>(state_or_phase), I32(ticks), I1(res), MBarrierScope(addr, scope))
)]
pub struct MBarrierTryWaitOp {
    pub addr: ValueId,
    #[name = "stateOrPhase"]
    pub state_or_phase: ValueId,
    pub ticks: Option<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
