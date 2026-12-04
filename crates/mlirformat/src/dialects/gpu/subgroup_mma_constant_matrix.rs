#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_constant_matrix`: GPU warp synchronous constant matrix
///
/// The `gpu.subgroup_mma_constant_matrix` creates a `!gpu.mma_matrix` with
/// constant elements.
///
/// The operation takes a scalar input and return a `!gpu.mma_matrix` where
/// each element of is equal to the operand constant. The destination
/// mma_matrix type must have elememt type equal to the constant type. Since
/// the layout of `!gpu.mma_matrix` is opaque this only support setting all the
/// elements to the same value.
///
/// This op is meant to be used along with `gpu.subgroup_mma_compute`.
///
/// Example:
///
/// ```mlir
///  %0 = gpu.subgroup_mma_constant_matrix %a :
///    !gpu.mma_matrix<16x16xf16, "AOp">
///  %1 = gpu.subgroup_mma_constant_matrix %b :
///    !gpu.mma_matrix<16x16xf32, "COp">
/// ```
#[mlir::op("gpu.subgroup_mma_constant_matrix", format = "$value attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct SubgroupMmaConstantMatrixOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(el = res)]
    pub value_ty: Type<'a>,
    pub res: Type<'a>,
}
