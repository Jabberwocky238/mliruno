#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Minimum`: Minimum.
///
/// Elementwise minimum of input1 and input2. Axis of size 1 will be broadcast,
/// as necessary. Rank of input tensors must match. Integer element types are
/// always interpreted as signed.
/// NaN Propagation Mode is ignored for inputs using integer element types.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_minimum
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_minimum
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Minimum nan_mode = <Propagate>, %input1, %input2 : !spirv.arm.tensor<15x2x10x11xi32>, !spirv.arm.tensor<15x1x10x11xi32> -> !spirv.arm.tensor<15x2x10x11xi32>
/// %1 = spirv.Tosa.Minimum nan_mode = <Propagate>, %input1, %input2 : !spirv.arm.tensor<1x65531x2x1xf32>, !spirv.arm.tensor<1x1x2x1xf32> -> !spirv.arm.tensor<1x65531x2x1xf32>
/// ```
#[mlir::op("spirv.Tosa.Minimum", format = "`nan_mode` `=` $nan_mode `,` $input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("nan_mode" = C::DialectCases("spirv.tosa_ext_nan_propagation_mode_type", Pick::OneOf(&["Propagate", "Ignore"]))))]
pub struct TosaMinimumOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[attr(dialect = "spirv.tosa_ext_nan_propagation_mode_type")]
    pub nan_mode: Attribute<'a>,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
