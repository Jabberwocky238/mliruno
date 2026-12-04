#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.matmul_t_block_scaled`: Performs two dimensional matrix multiplications using block scaled tensors.
///
/// Performs two dimensional matrix multiplications using block scaled tensors. The block
/// dimension is always the the last dimension of the tensor, so the result is effectively
/// a matrix multiply of A by the transposed B matrix. If the N dimension of input B is of
/// size 1, the B matrix will be broadcast.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.matmul_t_block_scaled", results(output_data), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("block_size" = C::DialectCases("tosa.block_size", Pick::OneOf(&["BLOCK_SIZE_1", "BLOCK_SIZE_32"]))), kinds(results = [K::Tensor]))]
pub struct MatmulTBlockScaledOp<'a> {
    #[slot(a_data_ty)]
    pub a_data: ValueId,
    #[slot(a_scale_ty)]
    pub a_scale: ValueId,
    #[slot(b_data_ty)]
    pub b_data: ValueId,
    #[slot(b_scale_ty)]
    pub b_scale: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub a_data_ty: Type<'a>,
    pub a_scale_ty: Type<'a>,
    pub b_data_ty: Type<'a>,
    pub b_scale_ty: Type<'a>,
    pub output_data: Type<'a>,
}
