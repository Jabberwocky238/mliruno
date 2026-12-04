#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Scaled matrix fused multiply-add (MFMA) intrinsic with per-operand scaling.
/// The `opselA`/`opselB` and `scaleA`/`scaleB` arguments control the scaling
/// of input operands.
///
/// Example:
/// ```mlir
/// // Scaled MFMA with fp8 * fp8 inputs.
/// %r0 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %a, %a, %c, fp8_e4m3, fp8_e4m3, 0, %scaleA, 0, %scaleB :
///   (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
///
/// // Scaled MFMA with fp8 * bf8 inputs.
/// %r1 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %a, %a, %c, fp8_e4m3, fp8_e5m2, 0, %scaleA, 0, %scaleB :
///   (vector<8xi32>, vector<8xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
///
/// // Scaled MFMA with fp8 * fp6 inputs (6xi32 operand B).
/// %r2 = rocdl.mfma.scale.f32.32x32x64.f8f6f4 %a, %b6, %c, fp8_e4m3, fp6_e2m3, 0, %scaleA, 0, %scaleB :
///   (vector<8xi32>, vector<6xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
/// ```
#[mlir::op("rocdl.mfma.scale.f32.16x16x128.f8f6f4", format = "$a `,` $b `,` $c `,` $cbsz `,` $blgp `,` $opselA `,` $scaleA `,` $opselB `,` $scaleB attr-dict `:` functional-type($a $b $c $scaleA $scaleB, $res)", results(res), ods("cbsz" = C::Dialect("rocdl.matrix_format"), "blgp" = C::Dialect("rocdl.matrix_format"), "opselA" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "opselB" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Integer, K::Integer]))]
pub struct mfma_scale_f32_16x16x128_f8f6f4<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(scale_a_ty, name = "scaleA")]
    pub scale_a: ValueId,
    #[slot(scale_b_ty, name = "scaleB")]
    pub scale_b: ValueId,
    #[attr(dialect = "rocdl<matrix_format")]
    pub cbsz: Attribute<'a>,
    #[attr(dialect = "rocdl<matrix_format")]
    pub blgp: Attribute<'a>,
    #[attr(name = "opselA", int = "i32")]
    pub opsel_a: Attribute<'a>,
    #[attr(name = "opselB", int = "i32")]
    pub opsel_b: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_b_ty: Type<'a>,
    pub res: Type<'a>,
}
