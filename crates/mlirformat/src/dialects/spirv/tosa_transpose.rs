#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Transpose`: Transpose operator.
///
/// Permutes the dimensions of the input tensor input1 based on the perms
/// argument. Each value in the perms list must be a valid dimension of the
/// input tensor and may not be repeated.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_transpose
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_transpose
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Transpose perms = [2, 0, 1, 3], %input1 : !spirv.arm.tensor<14x28x1x61xi16> -> !spirv.arm.tensor<1x14x28x61xi16>
/// %1 = spirv.Tosa.Transpose perms = [2, 0, 1], %input1 : !spirv.arm.tensor<42x22x49xi1> -> !spirv.arm.tensor<49x42x22xi1>
/// ```
///
/// Generic form only (directive `custom<SPIRV_I32_1DArmTensor>`).
#[mlir::op("spirv.Tosa.Transpose", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaTransposeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub perms: Attribute<'a>,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}
