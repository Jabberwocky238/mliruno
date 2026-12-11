use super::*;

#[mlir::op(
    "rocdl.s.wakeup.barrier",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct WakeupBarrierOp {
    pub ptr: ValueId,
}
