#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Scaled Wave Matrix Multiply-Accumulate (WMMA) with per-operand scaling.
///
/// Example:
/// ```mlir
/// // Scaled WMMA with f8f6f4 format inputs.
/// %r = rocdl.wmma.scale.f32.16x16x128.f8f6f4 %a, %b, %c, %scaleA, %scaleB
///   fmtA = fp8_e4m3, fmtB = fp8_e4m3, modC = none,
///   scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 :
///   (vector<16xi32>, vector<16xi32>, vector<8xf32>, i32, i32) -> vector<8xf32>
/// ```
#[mlir::op("rocdl.wmma.scale16.f32.16x16x128.f8f6f4", format = "$a `,` $b `,` $c `,` $scaleA `,` $scaleB `,` `fmtA` `=` $fmtA `,` `fmtB` `=` $fmtB `,` `modC` `=` $modC `,` `scaleAType` `=` $scaleAType `,` `fmtScaleA` `=` $fmtScaleA `,` `scaleBType` `=` $scaleBType `,` `fmtScaleB` `=` $fmtScaleB attr-dict `:` functional-type($a $b $c $scaleA $scaleB, $res)", results(res), ods("fmtA" = C::Dialect("rocdl.matrix_format"), "fmtB" = C::Dialect("rocdl.matrix_format"), "modC" = C::Dialect("rocdl.wmma_c_modifier"), "scaleAType" = C::Dialect("rocdl.wmma_matrix_scale"), "fmtScaleA" = C::Dialect("rocdl.wmma_matrix_scale_format"), "scaleBType" = C::Dialect("rocdl.wmma_matrix_scale"), "fmtScaleB" = C::Dialect("rocdl.wmma_matrix_scale_format"), "reuseA" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "reuseB" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Any, K::Any, K::Any, K::Integer, K::Integer]))]
pub struct wmma_scale16_f32_16x16x128_f8f6f4<'a> {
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
    #[attr(name = "fmtA", dialect = "rocdl<matrix_format", default = "fp8_e4m3")]
    pub fmt_a: Option<Attribute<'a>>,
    #[attr(name = "fmtB", dialect = "rocdl<matrix_format", default = "fp8_e4m3")]
    pub fmt_b: Option<Attribute<'a>>,
    #[attr(name = "modC", dialect = "rocdl<wmma_c_modifier", default = "none")]
    pub mod_c: Option<Attribute<'a>>,
    #[attr(name = "scaleAType", dialect = "rocdl<wmma_matrix_scale", default = "row0")]
    pub scale_a_type: Option<Attribute<'a>>,
    #[attr(name = "fmtScaleA", dialect = "rocdl<wmma_matrix_scale_format", default = "e8")]
    pub fmt_scale_a: Option<Attribute<'a>>,
    #[attr(name = "scaleBType", dialect = "rocdl<wmma_matrix_scale", default = "row0")]
    pub scale_b_type: Option<Attribute<'a>>,
    #[attr(name = "fmtScaleB", dialect = "rocdl<wmma_matrix_scale_format", default = "e8")]
    pub fmt_scale_b: Option<Attribute<'a>>,
    #[attr(name = "reuseA", int = "i1", default = "0")]
    pub reuse_a: Option<Attribute<'a>>,
    #[attr(name = "reuseB", int = "i1", default = "0")]
    pub reuse_b: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    #[dtype(is = i64)]
    pub scale_a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub scale_b_ty: Type<'a>,
    pub res: Type<'a>,
}
