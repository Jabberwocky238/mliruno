use super::*;

/// It signals the arrival at the named barrier.
#[mlir::op(
    "xegpu.nbarrier_arrive",
    format = "$nbarrier attr-dict `:` qualified(type($nbarrier))",
    traits(AnyTypeOf<XeGPU_Nbarrier>(nbarrier))
)]
pub struct NbarrierArriveOp {
    pub nbarrier: ValueId,
}
