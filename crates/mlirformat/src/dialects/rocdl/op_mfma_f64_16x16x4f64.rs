#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Double-precision matrix fused multiply-add (MFMA) intrinsic. On gfx94x,
/// the `blgp` immarg is a NEG bitfield rather than a B-lane permutation.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f64.16x16x4f64 %a0, %b0, %c0, 0, 0, neg_a|neg_b : (f64, f64, vector<4xf64>) -> vector<4xf64>
/// ```
#[mlir::op(
    "rocdl.mfma.f64.16x16x4f64",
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
    kinds(
        operands = [
            K::Any,
            K::Any,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::Float(FloatKind::F64),
        "b" = Tp::Float(FloatKind::F64),
        "c" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F64)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F64)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ])
    )
)]
pub struct mfma_f64_16x16x4f64<'a> {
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
    #[dtype(is = "vector<4xf64>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<4xf64>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mfma_f64_16x16x4f64_upstream {
            input: r#"llvm.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg2 : vector<32 x f32>, %arg3: i32,
                   %arg14 : vector<8xf16>, %arg15 : f64,
                   %arg16 : vector<4xf64>) -> vector<32 x f32> {
  %r0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 :
                            (f32, f32, vector<32 x f32>) -> vector<32 x f32>
  %r34 = rocdl.mfma.f64.16x16x4f64 %arg15, %arg15, %arg16, 0, 0, neg_a|neg_b :
                               (f64, f64, vector<4xf64>) -> vector<4xf64>
  llvm.return %r0 : vector<32 x f32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<8xf16>, %arg5: f64, %arg6: vector<4xf64>) -> vector<32xf32> {
    %0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = rocdl.mfma.f64.16x16x4f64 %arg5, %arg5, %arg6, 0, 0, neg_a|neg_b : (f64, f64, vector<4xf64>) -> vector<4xf64>
    llvm.return %0 : vector<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<32xf32> (f32, f32, vector<32xf32>, i32, vector<8xf16>, f64, vector<4xf64>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.xdlops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<8xf16>, %arg5: f64, %arg6: vector<4xf64>):
    %0 = "rocdl.mfma.f32.32x32x1f32"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b bcast_first_32>, cbsz = 0 : i32}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = "rocdl.mfma.f64.16x16x4f64"(%arg5, %arg5, %arg6) <{abid = 0 : i32, blgp = #rocdl<mfma_neg_modifier neg_a|neg_b>, cbsz = 0 : i32}> : (f64, f64, vector<4xf64>) -> vector<4xf64>
    "llvm.return"(%0) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
