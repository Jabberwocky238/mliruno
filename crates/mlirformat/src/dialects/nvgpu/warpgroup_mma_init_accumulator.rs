#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.warpgroup.mma.init.accumulator`: Initializes the accumulator matrix
///
/// This Op generates and initializes the accumulator matrix for
/// `nvgpu.warpgroup.mma` op to perform matrix-multiply-and-accumulate.
#[mlir::op("nvgpu.warpgroup.mma.init.accumulator", format = "attr-dict `->` type($matrixC)", results(matrix_c))]
pub struct WarpgroupMmaInitAccumulatorOp<'a> {
    #[dtype(name = "matrixC", strip = "nvgpu.warpgroup.accumulator")]
    pub matrix_c: Type<'a>,
}
