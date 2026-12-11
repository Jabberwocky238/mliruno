use super::*;

#[mlir::op(
    "rocdl.s.barrier",
    format = "attr-dict"
)]
pub struct SBarrierOp {
}
