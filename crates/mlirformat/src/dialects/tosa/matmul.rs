#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.matmul`: Matrix multiplication operator.
///
/// Performs two dimensional matrix multiplications.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
#[mlir::op("tosa.matmul", format = "$a `,` $b `,` $a_zp `,` $b_zp attr-dict `:` functional-type($a $b $a_zp $b_zp, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct MatMulOp<'a> {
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
