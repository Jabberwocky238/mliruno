#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Tanh`: Hyperbolic Tangent operator.
///
/// Elementwise Parameterized Hyperbolic Tangent: $ tanh(x) = \frac{1 - e^{-2x}}{1 + e^{-2x}} $.
///
/// For quantized integer data types, the `spirv.Tosa.Table` operator should be used instead.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_tanh
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_tanh
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Tanh %input : !spirv.arm.tensor<46x50x36xf16> -> !spirv.arm.tensor<46x50x36xf16>
/// ```
#[mlir::op("spirv.Tosa.Tanh", format = "$input attr-dict `:` qualified(type($input)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaTanhOp<'a> {
    #[slot(output)]
    pub input: ValueId,
    pub output: Type<'a>,
}
