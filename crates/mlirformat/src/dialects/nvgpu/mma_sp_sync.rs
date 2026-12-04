#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The `nvgu.mma.sp.sync` operation performs a warp-distributed MMA operation
/// where operand A is "structured sparse". In this case, the `matrixA` operand
/// represents the (warp-distributed) non-zero values of operand A, and the
/// `sparse_metadata` operand provides the indices.
///
/// The full description of the sparsity storage format and distribution scheme is
/// described in the PTX docs. This operation is meant to follow the semantic
/// described in the PTX documentation here:
/// https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#warp-level-matrix-instructions-for-sparse-mma
///
/// The way the indices are distributed among the threads in a warp is controlled
/// by the optional `sparsity_selector` operand, which is `0` by default. For
/// more information, please consult the PTX documentation linked above.
///
/// Example (targetingthe f16 16x8x32 `mma.sp` PTX instruction):
///
/// ```mlir
/// nvgpu.mma.sp.sync (%a, %b, %c) metadata (%meta) {mmaShape = [16, 8, 32]} :
///   (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
/// ```
#[mlir::op("nvgpu.mma.sp.sync", format = "`(` $matrixA`,` $matrixB`,` $matrixC `)` `metadata` `(` $sparseMetadata `)` attr-dict `:` `(` type($matrixA) `,` type($matrixB) `,` type($matrixC) `)` `->` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("sparsitySelector" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "tf32Enabled" = C::Unit), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct MmaSparseSyncOp<'a> {
    #[slot(matrix_a_ty, name = "matrixA")]
    pub matrix_a: ValueId,
    #[slot(matrix_b_ty, name = "matrixB")]
    pub matrix_b: ValueId,
    #[slot(matrix_c_ty, name = "matrixC")]
    pub matrix_c: ValueId,
    #[slot(sparse_metadata_ty, name = "sparseMetadata")]
    pub sparse_metadata: ValueId,
    #[attr(name = "mmaShape")]
    pub mma_shape: Attribute<'a>,
    #[attr(name = "sparsitySelector", int = "i32", default = "0")]
    pub sparsity_selector: Option<Attribute<'a>>,
    #[attr(name = "tf32Enabled")]
    pub tf32_enabled: bool,
    pub matrix_a_ty: Type<'a>,
    pub matrix_b_ty: Type<'a>,
    pub matrix_c_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub sparse_metadata_ty: Type<'a>,
    pub res: Type<'a>,
}
