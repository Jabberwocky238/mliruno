#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Matrix fused multiply-add (MFMA) intrinsic. Computes `D = A * B + C`
/// with matrix operands. The `cbsz`, `abid`, and `blgp` attributes control
/// broadcast and block layout modes.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f32.32x32x16.fp8.fp8 %a0, %b0, %c0, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
/// ```
#[mlir::op(
    "rocdl.mfma.f32.32x32x16.fp8.fp8",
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
            K::Any,
            K::Any,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "b" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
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
pub struct mfma_f32_32x32x16_fp8_fp8<'a> {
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
    #[dtype(is = i64)]
    pub a_ty: Type<'a>,
    #[dtype(is = i64)]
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
        accept mfma_f32_32x32x16_fp8_fp8_hand {
            input: r#"llvm.func @f(%a: i64, %b: i64, %c: vector<16xf32>) -> vector<16xf32> {
  %r = rocdl.mfma.f32.32x32x16.fp8.fp8 %a, %b, %c, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
  llvm.return %r : vector<16xf32>
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i64, %arg1: i64, %arg2: vector<16xf32>) -> vector<16xf32> {
    %0 = rocdl.mfma.f32.32x32x16.fp8.fp8 %arg0, %arg1, %arg2, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>
    llvm.return %0 : vector<16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xf32> (i64, i64, vector<16xf32>)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: vector<16xf32>):
    %0 = "rocdl.mfma.f32.32x32x16.fp8.fp8"(%arg0, %arg1, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xf32>) -> vector<16xf32>
    "llvm.return"(%0) : (vector<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
