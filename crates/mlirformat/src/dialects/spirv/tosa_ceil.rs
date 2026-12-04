#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Ceil`: Ceil operator.
///
/// Elementwise Ceiling operation. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_ceil
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_ceil
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Ceil %input1 : !spirv.arm.tensor<46x55x53xf16> -> !spirv.arm.tensor<46x55x53xf16>
/// ```
#[mlir::op("spirv.Tosa.Ceil", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaCeilOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}
