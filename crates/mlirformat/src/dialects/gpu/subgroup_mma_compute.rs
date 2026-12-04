#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_compute`: GPU warp synchronous matrix multiply accumulate
///
/// The `gpu.subgroup_mma_compute` operation performs a matrix-multiply accumulate (mma)
/// operation using all the threads in a subgroup.
///
/// This operation takes three `!gpu.mma_matrix`s as arguments: these hold `A`,
/// `B` and `C`operands for the mma operation. The operation performed is represented
/// as `C += A * B`. The op returns a `!gpu.mma_matrix` which contains the result of
/// the operation held by all threads in a subgroup. `a_transpose` or
/// `b_transpose` if present, signify that the respective operand was loaded in a
/// transposed manner. The transpose operands are required to map to correct
/// underlying intrisics but they currently do not seem to affect correctness
/// even if they are absent given that the operands were loaded correctly using
/// the `transpose` attribute in `gpu.subgroup_mma_load_matrix` op.
///
/// For integer types, the `A` and `B` matrices carry their signedness with their
/// types. The accumulator type is expected to be signless and imply a signed integer
/// with a greater width than the other two operands.
///
/// This op is meant to be used along with `gpu.subgroup_mma_store_matrix` and
/// `gpu.subgroup_mma_load_matrix` ops.
///
/// Example:
///
/// ```mlir
/// %D = gpu.subgroup_mma_compute_matrix %A, %B, %C :
///   !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">>
///   -> !gpu.mma_matrix<16x16xf16, "COp">
/// ```
#[mlir::op("gpu.subgroup_mma_compute", format = "$opA`,` $opB`,` $opC attr-dict `:` type($opA)`,` type($opB) `->` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("a_transpose" = C::Unit, "b_transpose" = C::Unit))]
pub struct SubgroupMmaComputeOp<'a> {
    #[slot(op_a_ty, name = "opA")]
    pub op_a: ValueId,
    #[slot(op_b_ty, name = "opB")]
    pub op_b: ValueId,
    #[slot(res, name = "opC")]
    pub op_c: ValueId,
    pub a_transpose: bool,
    pub b_transpose: bool,
    pub op_a_ty: Type<'a>,
    pub op_b_ty: Type<'a>,
    pub res: Type<'a>,
}
