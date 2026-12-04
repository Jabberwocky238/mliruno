#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Add`: Addition operator.
///
/// Elementwise Addition of input1 and input2. Axis of size 1 will be broadcast,
/// as necessary. Rank of input tensors must match. Integer element types are
/// always interpreted as signed. The behavior is undefined if the integer
/// addition overflows or underflows the signed integer range.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_add
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_add
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Add %input1, %input2 : !spirv.arm.tensor<4x7x3x10xi32>, !spirv.arm.tensor<4x7x3x1xi32> -> !spirv.arm.tensor<4x7x3x10xi32>
/// %0 = spirv.Tosa.Add %input1, %input2 : !spirv.arm.tensor<26x37x18xf16>, !spirv.arm.tensor<1x37x18xf16> -> !spirv.arm.tensor<26x37x18xf16>
/// ```
#[mlir::op("spirv.Tosa.Add", format = "$input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaAddOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
