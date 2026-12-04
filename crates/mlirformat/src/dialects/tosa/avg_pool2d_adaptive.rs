#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.avg_pool2d_adaptive`: Performs average pooling on the input with shape operands.
///
/// This performs an average pooling over the given input tensor. A sliding
/// window of size given by <kernel size> is passed over the input tensor, with
/// the mean value being placed in the output tensor. When calculating the
/// average, only the number of valid input tensor values, but not padding, are
/// used to calculate the divisor. Compared to avg_pool2d, the kernel/stride/
/// pad values are provided as inputs.
#[mlir::op("tosa.avg_pool2d_adaptive", format = "$input `,` $input_zp `,` $output_zp `,` $kernel `,` $stride `,` $pad attr-dict `:` functional-type($input $input_zp $output_zp $kernel $stride $pad, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Any, K::Any, K::Any, K::Any], results = [K::Tensor]))]
pub struct AvgPool2dAdaptiveOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    #[slot(kernel_ty)]
    pub kernel: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    pub acc_type: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub kernel_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub pad_ty: Type<'a>,
    pub output: Type<'a>,
}
