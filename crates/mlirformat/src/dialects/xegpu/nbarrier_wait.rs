use super::*;

/// It waits for a named barrier.
#[mlir::op(
    "xegpu.nbarrier_wait",
    format = "$nbarrier attr-dict `:` qualified(type($nbarrier))"
)]
pub struct NbarrierWaitOp {
    pub nbarrier: ValueId,
}
