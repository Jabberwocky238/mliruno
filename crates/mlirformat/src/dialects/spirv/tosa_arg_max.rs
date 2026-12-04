#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.ArgMax`: Perform argmax on the input.
///
/// Returns the index with the largest value across the given axis of the
/// input tensor. If multiple locations have equal values, returns the first
/// match along the search axis.
/// NaN Propagation Mode is ignored for inputs using integer element types.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_argmax
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_argmax
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.ArgMax axis = 3, nan_mode = <Propagate>, %input : !spirv.arm.tensor<3x28x17x17xi8> -> !spirv.arm.tensor<3x28x17xi32>
/// %2 = spirv.Tosa.ArgMax axis = 2, nan_mode = <Propagate>, %input : !spirv.arm.tensor<2x2x7x14xf32> -> !spirv.arm.tensor<2x2x14xi32>
/// ```
#[mlir::op("spirv.Tosa.ArgMax", format = "`axis` `=` $axis `,` `nan_mode` `=` $nan_mode `,` $input attr-dict `:` qualified(type($input)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("nan_mode" = C::DialectCases("spirv.tosa_ext_nan_propagation_mode_type", Pick::OneOf(&["Propagate", "Ignore"]))))]
pub struct TosaArgMaxOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_nan_propagation_mode_type")]
    pub nan_mode: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
