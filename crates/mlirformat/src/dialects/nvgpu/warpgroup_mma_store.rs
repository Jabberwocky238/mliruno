use super::*;

#[mlir::op(
    "nvgpu.warpgroup.mma.store",
    format = "$matrixD `,` $dstMemref attr-dict `:` type($matrixD) `to` type($dstMemref)",
    traits(WarpgroupMmaStore(matrix_d, dst_memref), Writes(dst_memref))
)]
pub struct WarpgroupMmaStoreOp {
    #[name = "matrixD"]
    #[dtype(stripped = "!nvgpu.warpgroup.accumulator")]
    pub matrix_d: ValueId,
    #[name = "dstMemref"]
    pub dst_memref: ValueId,
}
