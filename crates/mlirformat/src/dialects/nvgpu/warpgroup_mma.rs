use super::*;

#[mlir::op(
    "nvgpu.warpgroup.mma",
    format = "$descriptorA`,` $descriptorB`,` $matrixC attr-dict `:` type($descriptorA) `,` type($descriptorB) `,` type($matrixC) `->` type($matrixD)"
)]
pub struct WarpgroupMmaOp {
    #[name = "descriptorA"]
    #[dtype(stripped = "!nvgpu.warpgroup.descriptor")]
    pub descriptor_a: ValueId,
    #[name = "descriptorB"]
    #[dtype(stripped = "!nvgpu.warpgroup.descriptor")]
    pub descriptor_b: ValueId,
    #[name = "waitGroup"]
    #[attr(int = "i64", default = "1")]
    pub wait_group: Option<Attribute<'static>>,
    #[name = "transposeA"]
    pub transpose_a: bool,
    #[name = "transposeB"]
    pub transpose_b: bool,
    #[name = "matrixC"]
    #[dtype(stripped = "!nvgpu.warpgroup.accumulator")]
    pub matrix_c: ValueId,
    #[name = "matrixD"]
    #[dtype(stripped = "!nvgpu.warpgroup.accumulator")]
    pub matrix_d: Type<'static>,
}
