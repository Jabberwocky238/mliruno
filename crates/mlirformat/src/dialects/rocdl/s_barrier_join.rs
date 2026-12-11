use super::*;

#[mlir::op(
    "rocdl.s.barrier.join",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct BarrierJoinOp {
    pub ptr: ValueId,
}
