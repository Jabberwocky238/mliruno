#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.conv2d_block_scaled`: Performs two dimensional convolution using block scaled tensors.
///
/// Performs a 2D convolution over the given input data and scales, using
/// the weight data and scales. Implementations may choose to skip calculation
/// of multiplies in the padding area.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.conv2d_block_scaled", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("block_size" = C::DialectCases("tosa.block_size", Pick::OneOf(&["BLOCK_SIZE_1", "BLOCK_SIZE_32"]))), kinds(operands = [K::Any, K::Any, K::Any, K::Any, K::Tensor, K::Any, K::Any, K::Any], results = [K::Tensor]))]
pub struct Conv2DBlockScaledOp<'a> {
    #[slot(input_data_ty)]
    pub input_data: ValueId,
    #[slot(input_scale_ty)]
    pub input_scale: ValueId,
    #[slot(weight_data_ty)]
    pub weight_data: ValueId,
    #[slot(weight_scale_ty)]
    pub weight_scale: ValueId,
    #[slot(bias_ty)]
    pub bias: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(dilation_ty)]
    pub dilation: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub input_data_ty: Type<'a>,
    pub input_scale_ty: Type<'a>,
    pub weight_data_ty: Type<'a>,
    pub weight_scale_ty: Type<'a>,
    pub bias_ty: Type<'a>,
    pub pad_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub dilation_ty: Type<'a>,
    pub output: Type<'a>,
}
