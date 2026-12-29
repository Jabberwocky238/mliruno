use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvgpu.mma.sync",
    format = "`(` $matrixA`,` $matrixB`,` $matrixC `)` attr-dict `:` `(` type($matrixA) `,` type($matrixB) `,` type($matrixC) `)` `->` type($res)",
    traits(Pure, SameAbElement(matrix_a, matrix_b), NvgpuMmaSync(matrix_a, matrix_b, matrix_c, mma_shape, tf32_enabled))
)]
pub struct MmaSyncOp {
    #[name = "matrixA"]
    pub matrix_a: ValueId,
    #[name = "matrixB"]
    pub matrix_b: ValueId,
    #[name = "matrixC"]
    pub matrix_c: ValueId,
    #[name = "mmaShape"]
    pub mma_shape: Attr,
    #[name = "tf32Enabled"]
    pub tf32_enabled: bool,
    pub res: Ty,
}
