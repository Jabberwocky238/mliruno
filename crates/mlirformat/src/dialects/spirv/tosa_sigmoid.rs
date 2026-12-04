#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Sigmoid`: Sigmoid operator.
///
/// Applies the sigmoid logistic function to each element of the input tensor:
/// $ sigmoid(x) = \frac{1}{1 + e^{-x}} $.
///
/// For quantized integer data types, the `spirv.Tosa.Table` operator should be used instead.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_sigmoid
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_sigmoid
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Sigmoid %input : !spirv.arm.tensor<28x43x45xf32> -> !spirv.arm.tensor<28x43x45xf32>
/// ```
#[mlir::op("spirv.Tosa.Sigmoid", format = "$input attr-dict `:` qualified(type($input)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaSigmoidOp<'a> {
    #[slot(output)]
    pub input: ValueId,
    pub output: Type<'a>,
}
