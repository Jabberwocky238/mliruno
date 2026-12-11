use super::*;

/// MBarrier Initialization Op
#[mlir::op(
    "nvvm.mbarrier.init",
    format = "$addr `,` $count (`,` `predicate` `=` $predicate^)? attr-dict `:` type(operands)"
)]
pub struct MBarrierInitOp {
    pub addr: ValueId,
    pub count: ValueId,
    pub predicate: Option<ValueId>,
}
