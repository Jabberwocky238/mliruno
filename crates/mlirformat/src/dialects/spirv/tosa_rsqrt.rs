#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Rsqrt`: Reverse Square Root operator.
///
/// Elementwise Reciprocal Square Root operation ($ 1/sqrt $). Input and
/// Output types must match. For integer operation, a table should be used
/// with the appropriate ranges.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_rsqrt
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_rsqrt
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Rsqrt %input1 : !spirv.arm.tensor<40x57x56xf32> -> !spirv.arm.tensor<40x57x56xf32>
/// ```
#[mlir::op("spirv.Tosa.Rsqrt", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaRsqrtOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}
