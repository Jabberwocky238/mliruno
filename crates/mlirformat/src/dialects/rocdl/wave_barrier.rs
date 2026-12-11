use super::*;

#[mlir::op(
    "rocdl.wave.barrier",
    format = "attr-dict"
)]
pub struct WaveBarrierOp {
}
