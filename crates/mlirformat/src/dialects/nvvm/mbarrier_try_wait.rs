use super::*;

/// MBarrier try wait on state or phase with an optional timelimit
#[mlir::op(
    "nvvm.mbarrier.try_wait",
    format = "$addr `,` $stateOrPhase (`,` $ticks^)? attr-dict `:` type(operands) `->` type($res)"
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
