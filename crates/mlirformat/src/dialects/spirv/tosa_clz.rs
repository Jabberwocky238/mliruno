#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Clz`: Count Leading Zero operator.
///
/// Elementwise Count Leading Zeros operation. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_clz
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_clz
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Clz %input1 : !spirv.arm.tensor<14x10x7x5xi32> -> !spirv.arm.tensor<14x10x7x5xi32>
/// ```
#[mlir::op("spirv.Tosa.Clz", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaClzOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}
