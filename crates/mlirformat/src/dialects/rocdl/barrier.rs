use super::*;

#[mlir::op(
    "rocdl.barrier",
    format = "attr-dict"
)]
pub struct BarrierOp {
}
