use super::*;

/// MBarrier expect-tx Operation
#[mlir::op(
    "nvvm.mbarrier.expect_tx",
    format = "$addr `,` $txcount attr-dict `:` type(operands)"
)]
pub struct MBarrierExpectTxOp {
    pub addr: ValueId,
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<CTA>")]
    pub scope: Option<Attribute<'static>>,
}
