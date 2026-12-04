#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.ReduceSum`: Reduce Sum operator.
///
/// Reduces a tensor along the given axis by computing the Sum of the axis.
/// Integer element types are always interpreted as signed. The behavior is
/// undefined if the integer addition overflows or underflows the signed
/// integer range.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reduce_sum
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reduce_sum
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.ReduceSum axis = 1, %input1 : !spirv.arm.tensor<20x24x22xi32> -> !spirv.arm.tensor<20x1x22xi32>
/// %1 = spirv.Tosa.ReduceSum axis = 1, %input1 : !spirv.arm.tensor<32x32x33xf32> -> !spirv.arm.tensor<32x1x33xf32>
/// ```
#[mlir::op("spirv.Tosa.ReduceSum", format = "`axis` `=` $axis `,` $input attr-dict `:` qualified(type($input)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaReduceSumOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
