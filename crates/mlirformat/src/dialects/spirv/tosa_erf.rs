#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Erf`: Gauss Error Function.
///
/// Gauss Error Function: $ erf(x) = \frac{2}{\sqrt{\pi}} \int_{0}^{x} e^{-t^2} dt $
/// For quantized integer data types, the `spirv.Tosa.Table` operator should be used instead.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_erf
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_erf
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Erf %input : !spirv.arm.tensor<47x38x51xf32> -> !spirv.arm.tensor<47x38x51xf32>
/// ```
#[mlir::op("spirv.Tosa.Erf", format = "$input attr-dict `:` qualified(type($input)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaErfOp<'a> {
    #[slot(output)]
    pub input: ValueId,
    pub output: Type<'a>,
}
