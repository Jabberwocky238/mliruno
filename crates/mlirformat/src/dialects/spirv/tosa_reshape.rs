#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Reshape`: Reshape operator.
///
/// Returns a tensor with the same type/values as the input, with a new shape
/// specified by the shape argument. Reshape may operate on tensors of any rank.
/// No data conversion happens during a reshape operation.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reshape
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reshape
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Reshape %input1, %shape : !spirv.arm.tensor<25x6x29x35xi16>, !spirv.arm.tensor<4xi32> -> !spirv.arm.tensor<125x6x7x29xi16>
/// %1 = spirv.Tosa.Reshape %input1, %shape : !spirv.arm.tensor<1x2x7x2xf32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<2x1x14xf32>
/// ```
#[mlir::op("spirv.Tosa.Reshape", format = "$input1 `,` $shape attr-dict `:` qualified(type($input1)) `,` qualified(type($shape)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaReshapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub input1_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub output: Type<'a>,
}
