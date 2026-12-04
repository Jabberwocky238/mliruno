#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgpu.warpgroup.mma.store` op performs the store of fragmented result
/// in $matrixD to given memref.
///
/// [See the details of register fragment layout for accumulator matrix D]
/// (https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#wgmma-64n16-d)
///
/// Note that, the op must be run with warp group.
#[mlir::op("nvgpu.warpgroup.mma.store", format = "$matrixD `,` $dstMemref attr-dict `:` type($matrixD) `to` type($dstMemref)", effects(write(operand = 1)), kinds(operands = [K::Any, K::MemRef]))]
pub struct WarpgroupMmaStoreOp<'a> {
    #[slot(matrix_d_ty, name = "matrixD")]
    pub matrix_d: ValueId,
    #[slot(dst_memref_ty, name = "dstMemref")]
    pub dst_memref: ValueId,
    #[dtype(strip = "nvgpu.warpgroup.accumulator")]
    pub matrix_d_ty: Type<'a>,
    pub dst_memref_ty: Type<'a>,
}
