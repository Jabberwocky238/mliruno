#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.matmul_t`: Matrix multiplication with transposed B operator.
///
/// Performs two dimensional matrix multiplications. `A` matrix is of shape
/// `N x H x C`. `B` matrix is of shape `D x W x C`. This is effectively a
/// matrix multiply of `A` by the transposed `B` matrix. If the batched
/// dimension of input `B` is of size 1, the `B` matrix is broadcast.
#[mlir::op("tosa.matmul_t", format = "$a `,` $b `,` $a_zp `,` $b_zp attr-dict `:` functional-type($a $b $a_zp $b_zp, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct MatMulTOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(a_zp_ty)]
    pub a_zp: ValueId,
    #[slot(b_zp_ty)]
    pub b_zp: ValueId,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub a_zp_ty: Type<'a>,
    pub b_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
