#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Conv2D`: 2D Convolution operator.
///
/// Performs a 2D convolution over the given tensor input, using the weight
/// tensor. Implementations may choose to skip calculation of multiplies in
/// the padding area.
///
/// Input and weight have respective zero point values provided in input_zp and weight_zp.
///
/// The behaviour is undefined if the accumulated result overflows or underflows.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_conv2d
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_conv2d
///
/// #### Example:
/// ```mlir
/// %7 = spirv.Tosa.Conv2D pad = [1, 0, 0, 0], stride = [1, 2], dilation = [7, 1], acc_type = <INT32>, local_bound = false, %input, %weight, %bias, %input_zp, %weight_zp : !spirv.arm.tensor<1x65535x3x1xi8>, !spirv.arm.tensor<7x1x1x1xi8>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x65536x2x7xi32>
/// %7 = spirv.Tosa.Conv2D pad = [0, 0, 0, 0], stride = [1, 1], dilation = [1, 1], acc_type = <FP16>, local_bound = true, %input, %weight, %bias, %input_zp, %weight_zp : !spirv.arm.tensor<1x34x18x27xf16>, !spirv.arm.tensor<11x1x1x27xf16>, !spirv.arm.tensor<11xf16>, !spirv.arm.tensor<1xf16>, !spirv.arm.tensor<1xf16> -> !spirv.arm.tensor<1x34x18x11xf16>
/// ```
///
/// Generic form only (directive `custom<SPIRV_I32_1DArmTensor>`).
#[mlir::op("spirv.Tosa.Conv2D", results(output), effects(), ods("acc_type" = C::DialectCases("spirv.tosa_ext_acc_type", Pick::OneOf(&["INT32", "FP16", "FP32", "INT48"])), "local_bound" = C::Bool))]
pub struct TosaConv2DOp<'a> {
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
    pub pad: Attribute<'a>,
    pub stride: Attribute<'a>,
    pub dilation: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_acc_type")]
    pub acc_type: Attribute<'a>,
    pub local_bound: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub weight_ty: Type<'a>,
    pub bias_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub weight_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
