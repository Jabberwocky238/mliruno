#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Maximum`: Maximum.
///
/// Elementwise maximum of input1 and input2. Axis of size 1 will be broadcast,
/// as necessary. Rank of input tensors must match. Integer element types are
/// always interpreted as signed.
/// NaN Propagation Mode is ignored for inputs using integer element types.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_maximum
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_maximum
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Maximum nan_mode = <Propagate>, %input1, %input2 : !spirv.arm.tensor<1x2x65533x1xi32>, !spirv.arm.tensor<1x2x65533x2xi32> -> !spirv.arm.tensor<1x2x65533x2xi32>
/// %1 = spirv.Tosa.Maximum nan_mode = <Ignore>, %input1, %input2 : !spirv.arm.tensor<1x12x14x7xf16>, !spirv.arm.tensor<11x12x14x7xf16> -> !spirv.arm.tensor<11x12x14x7xf16>
/// ```
#[mlir::op("spirv.Tosa.Maximum", format = "`nan_mode` `=` $nan_mode `,` $input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("nan_mode" = C::DialectCases("spirv.tosa_ext_nan_propagation_mode_type", Pick::OneOf(&["Propagate", "Ignore"]))))]
pub struct TosaMaximumOp<'a> {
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
