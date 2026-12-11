use super::*;

/// MBarrier Non-Blocking Test Wait Operation
#[mlir::op(
    "nvvm.mbarrier.test.wait",
    format = "$addr `,` $stateOrPhase attr-dict `:` type(operands) `->` type($res)"
)]
pub struct MBarrierTestWaitOp {
    pub addr: ValueId,
    #[name = "stateOrPhase"]
    pub state_or_phase: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
