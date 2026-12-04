#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgpu.mma.sync` op represents the warp-level matrix-multiply-and-
/// accumulate (mma) operation that is compatible with `nvvm.mma.sync`.
/// The operands and results vector sizes are thread-level onwership to
/// the warp-level mma operation shape. `mmaShape` attribute holds the
/// warp-level matrix-multiply shape.
///
/// The `nvgpu.mma.sync` op serves as an intermediate point between lowering from
/// `vector.contract` to `nvvm.mma.sync`.
///
/// This operation is meant to follow the semantic of described here:
///   https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#warp-level-matrix-instructions-mma
///
/// Example:
///
/// ```mlir
/// %res = nvgpu.mma.sync (%matrixA, %matrixB, %matrixC) {mmaShape = [16, 8, 16]} :
///     (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf32>) -> vector<2x2xf32>
/// ```
#[mlir::op("nvgpu.mma.sync", format = "`(` $matrixA`,` $matrixB`,` $matrixC `)` attr-dict `:` `(` type($matrixA) `,` type($matrixB) `,` type($matrixC) `)` `->` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("tf32Enabled" = C::Unit), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct MmaSyncOp<'a> {
    #[slot(matrix_a_ty, name = "matrixA")]
    pub matrix_a: ValueId,
    #[slot(matrix_b_ty, name = "matrixB")]
    pub matrix_b: ValueId,
    #[slot(matrix_c_ty, name = "matrixC")]
    pub matrix_c: ValueId,
    #[attr(name = "mmaShape")]
    pub mma_shape: Attribute<'a>,
    #[attr(name = "tf32Enabled")]
    pub tf32_enabled: bool,
    pub matrix_a_ty: Type<'a>,
    pub matrix_b_ty: Type<'a>,
    pub matrix_c_ty: Type<'a>,
    pub res: Type<'a>,
}
