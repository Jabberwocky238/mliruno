#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.IntDiv`: Integer Divide operator.
///
/// Elementwise Integer Divide of input1 by input2. Axis of size 1 will be
/// broadcast as necessary. Rank of input tensors must match.  Integer element
/// types are always interpreted as signed. The behavior is undefined if the
/// divisor value is equal to zero and if the divisor value is min_value<si32>
/// and the dividend is -1.
///
/// The result of the divide is truncated towards zero. Expected use is for
/// operations on non-scaled integers. Floating point divide should use
/// `spirv.Tosa.Reciprocal` and `spirv.Tosa.Mul`. Quantized integer divide
/// should use `spirv.Tosa.Table`(for $ 1/x $) and `spirv.Tosa.Mul`.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_intdiv
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_intdiv
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.IntDiv %input1, %input2 : !spirv.arm.tensor<1x65533x1xi32>, !spirv.arm.tensor<2x65533x1xi32> -> !spirv.arm.tensor<2x65533x1xi32>
/// ```
#[mlir::op("spirv.Tosa.IntDiv", format = "$input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaIntDivOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
