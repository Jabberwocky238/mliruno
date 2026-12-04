#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.avg_pool2d`: Performs average pooling on the input.
///
/// This performs an average pooling over the given input tensor. A sliding
/// window of size given by <kernel size> is passed over the input tensor, with
/// the mean value being placed in the output tensor. When calculating the
/// average, only the number of valid input tensor values, but not padding, are
/// used to calculate the divisor.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
#[mlir::op("tosa.avg_pool2d", format = "$input `,` $input_zp `,` $output_zp attr-dict `:` functional-type($input $input_zp $output_zp, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct AvgPool2dOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    #[attr(dense = "i64")]
    pub kernel: Attribute<'a>,
    #[attr(dense = "i64")]
    pub stride: Attribute<'a>,
    #[attr(dense = "i64")]
    pub pad: Attribute<'a>,
    pub acc_type: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
