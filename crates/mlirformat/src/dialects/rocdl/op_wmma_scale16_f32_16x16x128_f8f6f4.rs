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
#[mlir::op(
    "rocdl.wmma.scale16.f32.16x16x128.f8f6f4",
    format = "$a `,` $b `,` $c `,` $scaleA `,` $scaleB `,` `fmtA` `=` $fmtA `,` `fmtB` `=` $fmtB `,` `modC` `=` $modC `,` `scaleAType` `=` $scaleAType `,` `fmtScaleA` `=` $fmtScaleA `,` `scaleBType` `=` $scaleBType `,` `fmtScaleB` `=` $fmtScaleB attr-dict `:` functional-type($a $b $c $scaleA $scaleB, $res)",
    results(res),
    ods(
        "fmtA" = C::Dialect("rocdl.matrix_format"),
        "fmtB" = C::Dialect("rocdl.matrix_format"),
        "modC" = C::Dialect("rocdl.wmma_c_modifier"),
        "scaleAType" = C::Dialect("rocdl.wmma_matrix_scale"),
        "fmtScaleA" = C::Dialect("rocdl.wmma_matrix_scale_format"),
        "scaleBType" = C::Dialect("rocdl.wmma_matrix_scale"),
        "fmtScaleB" = C::Dialect("rocdl.wmma_matrix_scale_format"),
        "reuseA" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "reuseB" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(operands = [
        K::Any,
        K::Any,
        K::Any,
        K::Integer,
        K::Integer
    ]),
    types(
        "a" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Elem(&Tp::Int(
                None,
                None
            ))
        ]),
        "b" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Elem(&Tp::Int(
                None,
                None
            ))
        ]),
        "c" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ]),
        "scaleA" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "scaleB" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ])
    )
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_scale16_f32_16x16x128_f8f6f4_accept_0 {
            input: r#"llvm.func @rocdl_wmma_scale_ops(%a_f8: vector<8xi32>, %a_f4: vector<4xi32>, %c_f32: vector<4xf32>, %c16_f32: vector<16xf32>,
                                 %scale_i32: i32, %scale_i64: i64) {
  %r0 = rocdl.wmma.scale.f32.16x16x128.f8f6f4 %a_f8, %a_f8, %c_f32, %scale_i32, %scale_i32, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>

  %r1 = rocdl.wmma.scale16.f32.16x16x128.f8f6f4 %a_f8, %a_f8, %c_f32, %scale_i64, %scale_i64, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i64, i64) -> vector<4xf32>

  %r2 = rocdl.wmma.scale.f32.32x16x128.f4 %a_f4, %a_f4, %c16_f32, %scale_i32, %scale_i32, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>

  %r3 = rocdl.wmma.scale16.f32.32x16x128.f4 %a_f4, %a_f4, %c16_f32, %scale_i64, %scale_i64, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i64, i64) -> vector<16xf32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl_wmma_scale_ops(%arg0: vector<8xi32>, %arg1: vector<4xi32>, %arg2: vector<4xf32>, %arg3: vector<16xf32>, %arg4: i32, %arg5: i64) {
    %0 = rocdl.wmma.scale.f32.16x16x128.f8f6f4 %arg0, %arg0, %arg2, %arg4, %arg4, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %1 = rocdl.wmma.scale16.f32.16x16x128.f8f6f4 %arg0, %arg0, %arg2, %arg5, %arg5, fmtA = fp4_e2m1, fmtB = fp4_e2m1, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i64, i64) -> vector<4xf32>
    %2 = rocdl.wmma.scale.f32.32x16x128.f4 %arg1, %arg1, %arg3, %arg4, %arg4, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %3 = rocdl.wmma.scale16.f32.32x16x128.f4 %arg1, %arg1, %arg3, %arg5, %arg5, modC = none, scaleAType = row0, fmtScaleA = e8, scaleBType = row0, fmtScaleB = e8 : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i64, i64) -> vector<16xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<8xi32>, vector<4xi32>, vector<4xf32>, vector<16xf32>, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "rocdl_wmma_scale_ops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi32>, %arg1: vector<4xi32>, %arg2: vector<4xf32>, %arg3: vector<16xf32>, %arg4: i32, %arg5: i64):
    %0 = "rocdl.wmma.scale.f32.16x16x128.f8f6f4"(%arg0, %arg0, %arg2, %arg4, %arg4) <{fmtA = #rocdl<matrix_format fp4_e2m1>, fmtB = #rocdl<matrix_format fp4_e2m1>, fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i32, i32) -> vector<4xf32>
    %1 = "rocdl.wmma.scale16.f32.16x16x128.f8f6f4"(%arg0, %arg0, %arg2, %arg5, %arg5) <{fmtA = #rocdl<matrix_format fp4_e2m1>, fmtB = #rocdl<matrix_format fp4_e2m1>, fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<8xi32>, vector<8xi32>, vector<4xf32>, i64, i64) -> vector<4xf32>
    %2 = "rocdl.wmma.scale.f32.32x16x128.f4"(%arg1, %arg1, %arg3, %arg4, %arg4) <{fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i32, i32) -> vector<16xf32>
    %3 = "rocdl.wmma.scale16.f32.32x16x128.f4"(%arg1, %arg1, %arg3, %arg5, %arg5) <{fmtScaleA = #rocdl<wmma_matrix_scale_format e8>, fmtScaleB = #rocdl<wmma_matrix_scale_format e8>, modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false, scaleAType = #rocdl<wmma_matrix_scale row0>, scaleBType = #rocdl<wmma_matrix_scale row0>}> : (vector<4xi32>, vector<4xi32>, vector<16xf32>, i64, i64) -> vector<16xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
