#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Matrix fused multiply-add (MFMA) intrinsic. Computes `D = A * B + C`
/// with matrix operands. The `cbsz`, `abid`, and `blgp` attributes control
/// broadcast and block layout modes.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f32.16x16x4f16 %a0, %b0, %c0, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
/// ```
#[mlir::op(
    "rocdl.mfma.f32.16x16x4f16",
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
        "blgp" = C::Dialect("rocdl.mfma_perm_b")
    ),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F16)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "b" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F16)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "c" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ])
    )
)]
pub struct mfma_f32_16x16x4f16<'a> {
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
    #[attr(dialect = "rocdl<mfma_perm_b")]
    pub blgp: Attribute<'a>,
    #[dtype(is = "vector<4xf16>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<4xf16>")]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mfma_f32_16x16x4f16_upstream {
            input: r#"llvm.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg2 : vector<32 x f32>, %arg3: i32,
                   %arg4 : vector<16 x f32>, %arg5 : vector<4xf32>,
                   %arg6 : vector<4xf16>, %arg7 : vector<32 x i32>,
                   %arg8 : vector<16 x i32>, %arg9 : vector<4xi32>,
                   %arg10 : vector<2xi16>, %arg11 : i64,
                   %arg14 : vector<8xf16>, %arg15 : f64,
                   %arg16 : vector<4xf64>) -> vector<32 x f32> {
  %r0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 :
                            (f32, f32, vector<32 x f32>) -> vector<32 x f32>
  %r6 = rocdl.mfma.f32.16x16x4f16 %arg6, %arg6, %arg4, 0, 0, none :
                            (vector<4xf16>, vector<4xf16>, vector<16 x f32>) -> vector<16 x f32>
  %r10 = rocdl.mfma.i32.32x32x4i8 %arg3, %arg3, %arg7, 0, 0, none :
                            (i32, i32, vector<32 x i32>) -> vector<32 x i32>
  %r13 = rocdl.mfma.i32.32x32x8i8 %arg3, %arg3, %arg8, 0, 0, none :
                            (i32, i32, vector<16 x i32>) -> vector<16 x i32>
  %r14 = rocdl.mfma.i32.16x16x16i8 %arg3, %arg3, %arg9, 0, 0, none :
                            (i32, i32, vector<4xi32>) -> vector<4xi32>
  %r15 = rocdl.mfma.f32.32x32x2bf16 %arg10, %arg10, %arg2, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<32 x f32>) -> vector<32 x f32>
  %r29 = rocdl.mfma.i32.16x16x64.i8 %arg9, %arg9, %arg9, 0, 0, none :
                              (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
  %r32 = rocdl.mfma.i32.32x32x32.i8 %arg9, %arg9, %arg8, 0, 0, none :
                               (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
  %r33 = rocdl.mfma.f32.32x32x16.f16 %arg14, %arg14, %arg4, 0, 0, none :
                               (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
  %r34 = rocdl.mfma.f64.16x16x4f64 %arg15, %arg15, %arg16, 0, 0, neg_a|neg_b :
                               (f64, f64, vector<4xf64>) -> vector<4xf64>
  llvm.return %r0 : vector<32 x f32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<4xf16>, %arg7: vector<32xi32>, %arg8: vector<16xi32>, %arg9: vector<4xi32>, %arg10: vector<2xi16>, %arg11: i64, %arg12: vector<8xf16>, %arg13: f64, %arg14: vector<4xf64>) -> vector<32xf32> {
    %0 = rocdl.mfma.f32.32x32x1f32 %arg0, %arg1, %arg2, 0, 0, bcast_first_32 : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = rocdl.mfma.f32.16x16x4f16 %arg6, %arg6, %arg4, 0, 0, none : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %2 = rocdl.mfma.i32.32x32x4i8 %arg3, %arg3, %arg7, 0, 0, none : (i32, i32, vector<32xi32>) -> vector<32xi32>
    %3 = rocdl.mfma.i32.32x32x8i8 %arg3, %arg3, %arg8, 0, 0, none : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %4 = rocdl.mfma.i32.16x16x16i8 %arg3, %arg3, %arg9, 0, 0, none : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %5 = rocdl.mfma.f32.32x32x2bf16 %arg10, %arg10, %arg2, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>
    %6 = rocdl.mfma.i32.16x16x64.i8 %arg9, %arg9, %arg9, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %7 = rocdl.mfma.i32.32x32x32.i8 %arg9, %arg9, %arg8, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
    %8 = rocdl.mfma.f32.32x32x16.f16 %arg12, %arg12, %arg4, 0, 0, none : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    %9 = rocdl.mfma.f64.16x16x4f64 %arg13, %arg13, %arg14, 0, 0, neg_a|neg_b : (f64, f64, vector<4xf64>) -> vector<4xf64>
    llvm.return %0 : vector<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<32xf32> (f32, f32, vector<32xf32>, i32, vector<16xf32>, vector<4xf32>, vector<4xf16>, vector<32xi32>, vector<16xi32>, vector<4xi32>, vector<2xi16>, i64, vector<8xf16>, f64, vector<4xf64>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.xdlops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<4xf16>, %arg7: vector<32xi32>, %arg8: vector<16xi32>, %arg9: vector<4xi32>, %arg10: vector<2xi16>, %arg11: i64, %arg12: vector<8xf16>, %arg13: f64, %arg14: vector<4xf64>):
    %0 = "rocdl.mfma.f32.32x32x1f32"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b bcast_first_32>, cbsz = 0 : i32}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    %1 = "rocdl.mfma.f32.16x16x4f16"(%arg6, %arg6, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xf16>, vector<4xf16>, vector<16xf32>) -> vector<16xf32>
    %2 = "rocdl.mfma.i32.32x32x4i8"(%arg3, %arg3, %arg7) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<32xi32>) -> vector<32xi32>
    %3 = "rocdl.mfma.i32.32x32x8i8"(%arg3, %arg3, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<16xi32>) -> vector<16xi32>
    %4 = "rocdl.mfma.i32.16x16x16i8"(%arg3, %arg3, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i32, i32, vector<4xi32>) -> vector<4xi32>
    %5 = "rocdl.mfma.f32.32x32x2bf16"(%arg10, %arg10, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<32xf32>) -> vector<32xf32>
    %6 = "rocdl.mfma.i32.16x16x64.i8"(%arg9, %arg9, %arg9) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    %7 = "rocdl.mfma.i32.32x32x32.i8"(%arg9, %arg9, %arg8) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
    %8 = "rocdl.mfma.f32.32x32x16.f16"(%arg12, %arg12, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    %9 = "rocdl.mfma.f64.16x16x4f64"(%arg13, %arg13, %arg14) <{abid = 0 : i32, blgp = #rocdl<mfma_neg_modifier neg_a|neg_b>, cbsz = 0 : i32}> : (f64, f64, vector<4xf64>) -> vector<4xf64>
    "llvm.return"(%0) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
