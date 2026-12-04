#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.depthwise_conv2d`: Depthwise 2D Convolution operator.
///
/// Performs 2D convolutions separately over each channel of the given tensor
/// input, using the weight tensor. Implementations may choose to skip
/// calculation of multiplies in the padding area.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
#[mlir::op("tosa.depthwise_conv2d", format = "$input `,` $weight `,` $bias `,` $input_zp `,` $weight_zp attr-dict `:` functional-type($input $weight $bias $input_zp $weight_zp, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("local_bound" = C::Bool), kinds(operands = [K::Tensor, K::Tensor, K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct DepthwiseConv2DOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(weight_ty)]
    pub weight: ValueId,
    #[slot(bias_ty)]
    pub bias: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(weight_zp_ty)]
    pub weight_zp: ValueId,
    #[attr(dense = "i64")]
    pub pad: Attribute<'a>,
    #[attr(dense = "i64")]
    pub stride: Attribute<'a>,
    #[attr(dense = "i64")]
    pub dilation: Attribute<'a>,
    pub acc_type: Attribute<'a>,
    #[attr(default = "false", optional)]
    pub local_bound: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub weight_ty: Type<'a>,
    pub bias_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub weight_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
