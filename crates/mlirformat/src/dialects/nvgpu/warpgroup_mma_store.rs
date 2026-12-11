use super::*;

#[mlir::op(
    "nvgpu.warpgroup.mma.store",
    format = "$matrixD `,` $dstMemref attr-dict `:` type($matrixD) `to` type($dstMemref)"
)]
pub struct WarpgroupMmaStoreOp {
    #[name = "matrixD"]
    #[dtype(stripped = "!nvgpu.warpgroup.accumulator")]
    pub matrix_d: ValueId,
    #[name = "dstMemref"]
    pub dst_memref: ValueId,
}
