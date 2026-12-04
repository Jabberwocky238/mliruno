#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Sin`: Sin operator.
///
/// Elementwise Sine operation for values given in radians. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_sin
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_sin
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Sin %input1 : !spirv.arm.tensor<49x38x58xf16> -> !spirv.arm.tensor<49x38x58xf16>
/// ```
#[mlir::op("spirv.Tosa.Sin", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaSinOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}
