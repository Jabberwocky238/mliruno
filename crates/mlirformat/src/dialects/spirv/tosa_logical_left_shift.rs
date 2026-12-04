#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.LogicalLeftShift`: Logical Left Shift operator.
///
/// Elementwise Logical Left Shift of input1 by the amount specified in input2.
/// Axis of size 1 will be broadcast, as necessary. Rank of input tensors
/// must match.  Integer element types are always interpreted as signed. The
/// behavior is undefined if the shift value is negative or greater or equal to
/// the bitwidth of the element type.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_logical_left_shift
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_logical_left_shift
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.LogicalLeftShift %input1, %shift : !spirv.arm.tensor<7x1x11x4xi8>, !spirv.arm.tensor<7x8x11x4xi8> -> !spirv.arm.tensor<7x8x11x4xi8>
/// ```
///
/// If an element of `%shift` is `2`, the matching element of `%input1` is
/// shifted left by 2 bits.
#[mlir::op("spirv.Tosa.LogicalLeftShift", format = "$input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaLogicalLeftShiftOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
