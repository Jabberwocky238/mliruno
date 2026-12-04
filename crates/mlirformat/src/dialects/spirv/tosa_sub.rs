#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Sub`: Subtraction operator.
///
/// Elementwise Subtraction of input1 and input2. Axis of size 1 will be
/// broadcast as necessary. Rank of input tensors must match. Integer element
/// types are always interpreted as signed. The behavior is undefined if the
/// integer subtraction overflows or underflows the signed integer range.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_sub
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_sub
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Sub %input1, %input2 : !spirv.arm.tensor<6x10x6x6xi32>, !spirv.arm.tensor<1x10x6x6xi32> -> !spirv.arm.tensor<6x10x6x6xi32>
/// %0 = spirv.Tosa.Sub %input1, %input2 : !spirv.arm.tensor<1x10x13x12xf16>, !spirv.arm.tensor<6x10x13x12xf16> -> !spirv.arm.tensor<6x10x13x12xf16>
/// ```
#[mlir::op("spirv.Tosa.Sub", format = "$input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaSubOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
