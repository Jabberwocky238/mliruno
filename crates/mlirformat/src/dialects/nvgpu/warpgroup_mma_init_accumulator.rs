use super::*;

/// Initializes the accumulator matrix
#[mlir::op(
    "nvgpu.warpgroup.mma.init.accumulator",
    format = "attr-dict `->` type($matrixC)"
)]
pub struct WarpgroupMmaInitAccumulatorOp {
    #[name = "matrixC"]
    #[dtype(stripped = "!nvgpu.warpgroup.accumulator")]
    pub matrix_c: Type<'static>,
}
