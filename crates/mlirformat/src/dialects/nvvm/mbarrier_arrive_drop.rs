use super::*;

/// MBarrier Arrive-Drop Operation
#[mlir::op(
    "nvvm.mbarrier.arrive_drop",
    format = "$addr (`,` $count^)? attr-dict `:` type($addr) (`->` type($res)^)?"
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
