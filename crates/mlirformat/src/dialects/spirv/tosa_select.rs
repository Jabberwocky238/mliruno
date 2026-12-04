#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Select`: Select operator.
///
/// Elementwise Select of the output based on a condition.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_select
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_select
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Select %cond, %trueVal, %falseVal : !spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8> -> !spirv.arm.tensor<4x6x4x5xi8>
/// %0 = spirv.Tosa.Select %cond, %trueVal, %falseVal : !spirv.arm.tensor<9x2x15x8xi1>, !spirv.arm.tensor<9x2x15x8xf16>, !spirv.arm.tensor<9x1x15x8xf16> -> !spirv.arm.tensor<9x2x15x8xf16>
/// ```
#[mlir::op("spirv.Tosa.Select", format = "$condition `,` $true_value `,` $false_value attr-dict `:` qualified(type($condition)) `,` qualified(type($true_value)) `,` qualified(type($false_value)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaSelectOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(true_value_ty)]
    pub true_value: ValueId,
    #[slot(false_value_ty)]
    pub false_value: ValueId,
    pub condition_ty: Type<'a>,
    pub true_value_ty: Type<'a>,
    pub false_value_ty: Type<'a>,
    pub output: Type<'a>,
}
