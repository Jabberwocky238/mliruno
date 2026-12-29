use super::*;

use mlircontext::Attr;

/// MBarrier Non-Blocking Test Wait Operation
#[mlir::op(
    "nvvm.mbarrier.test.wait",
    format = "$addr `,` $stateOrPhase attr-dict `:` type(operands) `->` type($res)",
    traits(BoolAttr(relaxed), AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr), AnyTypeOf<(I64, I32)>(state_or_phase), I1(res), MBarrierScope(addr, scope))
)]
pub struct MBarrierTestWaitOp {
    pub addr: ValueId,
    #[name = "stateOrPhase"]
    pub state_or_phase: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attr>,
    #[attr(default = "false")]
    pub relaxed: Option<Attr>,
    pub res: Ty,
}
