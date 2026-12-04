#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Matrix fused multiply-add (MFMA) intrinsic. Computes `D = A * B + C`
/// with matrix operands. The `cbsz`, `abid`, and `blgp` attributes control
/// broadcast and block layout modes.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f32.32x32x4bf16.1k %a0, %b0, %c0, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
/// ```
#[mlir::op(
    "rocdl.mfma.f32.32x32x4bf16.1k",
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
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "b" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            )),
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
                32
            )
        ]),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                32
            )
        ])
    )
)]
pub struct mfma_f32_32x32x4bf16_1k<'a> {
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
    #[dtype(is = "vector<4xi16>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<4xi16>")]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<32xf32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<32xf32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mfma_f32_32x32x4bf16_1k_upstream {
            input: r#"func.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg2 : vector<32xf32>, %arg3 : i32,
                   %arg4 : vector<16xf32>, %arg5 : vector<4xf32>,
                   %arg10 : vector<2xi16>, %arg11 : vector<4xi16>,
                   %arg16: vector<8xbf16>, %arg17 : vector<8xf16>) {
  %r1 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none :
                            (f32, f32, vector<16xf32>) -> vector<16xf32>
  %r19 = rocdl.mfma.f32.16x16x8bf16 %arg10, %arg10, %arg5, 0, 0, none :
                            (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
  %r20 = rocdl.mfma.f32.32x32x4bf16.1k %arg11, %arg11, %arg2, 0, 0, none :
                            (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
  llvm.return
}
"#,
            custom: r#"module {
  func.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<2xi16>, %arg7: vector<4xi16>, %arg8: vector<8xbf16>, %arg9: vector<8xf16>) {
    %0 = rocdl.mfma.f32.16x16x1f32 %arg0, %arg1, %arg4, 0, 0, none : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %1 = rocdl.mfma.f32.16x16x8bf16 %arg6, %arg6, %arg5, 0, 0, none : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %2 = rocdl.mfma.f32.32x32x4bf16.1k %arg7, %arg7, %arg2, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<32xf32>, i32, vector<16xf32>, vector<4xf32>, vector<2xi16>, vector<4xi16>, vector<8xbf16>, vector<8xf16>) -> (), sym_name = "rocdl.xdlops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>, %arg3: i32, %arg4: vector<16xf32>, %arg5: vector<4xf32>, %arg6: vector<2xi16>, %arg7: vector<4xi16>, %arg8: vector<8xbf16>, %arg9: vector<8xf16>):
    %0 = "rocdl.mfma.f32.16x16x1f32"(%arg0, %arg1, %arg4) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (f32, f32, vector<16xf32>) -> vector<16xf32>
    %1 = "rocdl.mfma.f32.16x16x8bf16"(%arg6, %arg6, %arg5) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<2xi16>, vector<2xi16>, vector<4xf32>) -> vector<4xf32>
    %2 = "rocdl.mfma.f32.32x32x4bf16.1k"(%arg7, %arg7, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
