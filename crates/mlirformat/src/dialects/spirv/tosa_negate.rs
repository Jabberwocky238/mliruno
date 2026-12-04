#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Negate`: Negate operator.
///
/// Elementwise Negation operation. Input and Output types must match. Integer
/// element types are always interpreted as signed. The behaviour is undefined
/// if the input value is min_value<si32>.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_negate
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_negate
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.Negate %input1, %input1_zp, %output_zp : !spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<3x1x65540x1xi8>
/// %2 = spirv.Tosa.Negate %input1, %input1_zp, %output_zp : !spirv.arm.tensor<2x7x15x13xf16>, !spirv.arm.tensor<1xf16>, !spirv.arm.tensor<1xf16> -> !spirv.arm.tensor<2x7x15x13xf16>
/// ```
#[mlir::op("spirv.Tosa.Negate", format = "$input1 `,` $input1_zp `,` $output_zp attr-dict `:` qualified(type($input1)) `,` qualified(type($input1_zp)) `,` qualified(type($output_zp)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaNegateOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    #[slot(input1_zp_ty)]
    pub input1_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub input1_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
