use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvgpu.warpgroup.mma",
    format = "$descriptorA`,` $descriptorB`,` $matrixC attr-dict `:` type($descriptorA) `,` type($descriptorB) `,` type($matrixC) `->` type($matrixD)",
    traits(WarpgroupMma(descriptor_a, descriptor_b, transpose_a, transpose_b, matrix_c, matrix_d))
)]
pub struct WarpgroupMmaOp {
    #[name = "descriptorA"]
    #[dtype(stripped = WarpgroupMatrixDescriptorType)]
    pub descriptor_a: ValueId,
    #[name = "descriptorB"]
    #[dtype(stripped = WarpgroupMatrixDescriptorType)]
    pub descriptor_b: ValueId,
    #[name = "waitGroup"]
    #[attr(int = "i64", default = "1")]
    pub wait_group: Option<Attr>,
    #[name = "transposeA"]
    pub transpose_a: bool,
    #[name = "transposeB"]
    pub transpose_b: bool,
    #[name = "matrixC"]
    #[dtype(stripped = WarpgroupAccumulatorType)]
    pub matrix_c: ValueId,
    #[name = "matrixD"]
    #[dtype(stripped = WarpgroupAccumulatorType)]
    pub matrix_d: Ty,
}
