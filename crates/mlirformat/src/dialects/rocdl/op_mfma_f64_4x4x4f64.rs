#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Double-precision matrix fused multiply-add (MFMA) intrinsic. On gfx94x,
/// the `blgp` immarg is a NEG bitfield rather than a B-lane permutation.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f64.4x4x4f64 %a0, %b0, %c0, 0, 0, neg_a|neg_b : (f64, f64, f64) -> f64
/// ```
#[mlir::op(
    "rocdl.mfma.f64.4x4x4f64",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    ods(
        "cbsz" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "abid" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "blgp" = C::Dialect("rocdl.mfma_neg_modifier")
    ),
    types(
        "a" = Tp::Float(FloatKind::F64),
        "b" = Tp::Float(FloatKind::F64),
        "c" = Tp::Float(FloatKind::F64),
        "res" = Tp::Float(FloatKind::F64)
    )
)]
pub struct mfma_f64_4x4x4f64<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'a>,
    #[attr(int = "i32")]
    pub abid: Attribute<'a>,
    #[attr(dialect = "rocdl<mfma_neg_modifier")]
    pub blgp: Attribute<'a>,
    #[dtype(is = f64)]
    pub a_ty: Type<'a>,
    #[dtype(is = f64)]
    pub b_ty: Type<'a>,
    #[dtype(is = f64)]
    pub c_ty: Type<'a>,
    #[dtype(is = f64)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mfma_f64_4x4x4f64_upstream {
            input: r#"func.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg4 : vector<16xf32>, %arg5 : vector<4xf32>,
                   %arg12 : vector<4xf64>, %arg13 : f64,
                   %arg16: vector<8xbf16>, %arg17 : vector<8xf16>) {
  %r1 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none :
                            (f32, f32, vector<16xf32>) -> vector<16xf32>
  %r26 = rocdl.mfma.f64.4x4x4f64 %arg13, %arg13, %arg13, 0, 0, none :
                            (f64, f64, f64) -> f64
  llvm.return
}
"#,
            custom: r#"module {
  func.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<16xf32>, %arg3: vector<4xf32>, %arg4: vector<4xf64>, %arg5: f64, %arg6: vector<8xbf16>, %arg7: vector<8xf16>) {
    %0 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg2, 0, 0, none : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %1 = rocdl.mfma.f64.4x4x4f64 %arg5, %arg5, %arg5, 0, 0, none : (f64, f64, f64) -> f64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<16xf32>, vector<4xf32>, vector<4xf64>, f64, vector<8xbf16>, vector<8xf16>) -> (), sym_name = "rocdl.xdlops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<16xf32>, %arg3: vector<4xf32>, %arg4: vector<4xf64>, %arg5: f64, %arg6: vector<8xbf16>, %arg7: vector<8xf16>):
    %0 = "rocdl.mfma.f32.16x16x1f32"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %1 = "rocdl.mfma.f64.4x4x4f64"(%arg5, %arg5, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_neg_modifier none>, cbsz = 0 : i32}> : (f64, f64, f64) -> f64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
