#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.MatMul`: Matrix Multiplication operator.
///
/// Performs two dimensional matrix multiplications.
///
/// A, B are the inputs with respective zero point values in A_zp, B_zp.
///
/// The behaviour is undefined if the accumulated result overflows or underflows.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_matmul
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_matmul
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.MatMul %A, %B, %A_zp, %B_zp : !spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<8x2x8xi32>
/// %2 = spirv.Tosa.MatMul %A, %B, %A_zp, %B_zp : !spirv.arm.tensor<15x39x50xf16>, !spirv.arm.tensor<15x50x24xf16>, !spirv.arm.tensor<1xf16>, !spirv.arm.tensor<1xf16> -> !spirv.arm.tensor<15x39x24xf16>
/// ```
#[mlir::op("spirv.Tosa.MatMul", format = "$A `,` $B `,` $A_zp `,` $B_zp attr-dict `:` qualified(type($A)) `,` qualified(type($B)) `,` qualified(type($A_zp)) `,` qualified(type($B_zp)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaMatMulOp<'a> {
    #[slot(a_ty, name = "A")]
    pub a: ValueId,
    #[slot(b_ty, name = "B")]
    pub b: ValueId,
    #[slot(a_zp_ty, name = "A_zp")]
    pub a_zp: ValueId,
    #[slot(b_zp_ty, name = "B_zp")]
    pub b_zp: ValueId,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub a_zp_ty: Type<'a>,
    pub b_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
