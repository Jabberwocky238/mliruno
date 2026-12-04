#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Matrix fused multiply-add (MFMA) intrinsic. Computes `D = A * B + C`
/// with matrix operands. The `cbsz`, `abid`, and `blgp` attributes control
/// broadcast and block layout modes.
///
/// Example:
/// ```mlir
/// %r0 = mfma.i32.32x32x16.i8 %a0, %b0, %c0, 0, 0, none : (i64, i64, vector<16xi32>) -> vector<16xi32>
/// ```
#[mlir::op(
    "rocdl.mfma.i32.32x32x16.i8",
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
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ])
    )
)]
pub struct mfma_i32_32x32x16_i8<'a> {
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
    #[dtype(is = "vector<16xi32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<16xi32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mfma_i32_32x32x16_i8_upstream {
            input: r#"func.func @rocdl.xdlops(%arg0 : f32, %arg1 : f32,
                   %arg8 : vector<16xi32>, %arg9 : vector<4xi32>,
                   %arg14 : i64, %arg15 : vector<2xf32>,
                   %arg16: vector<8xbf16>, %arg17 : vector<8xf16>) {
  %r28 = rocdl.mfma.i32.32x32x16.i8 %arg14, %arg14, %arg8, 0, 0, none :
                            (i64, i64, vector<16xi32>) -> vector<16xi32>
  llvm.return
}
"#,
            custom: r#"module {
  func.func @rocdl.xdlops(%arg0: f32, %arg1: f32, %arg2: vector<16xi32>, %arg3: vector<4xi32>, %arg4: i64, %arg5: vector<2xf32>, %arg6: vector<8xbf16>, %arg7: vector<8xf16>) {
    %0 = rocdl.mfma.i32.32x32x16.i8 %arg4, %arg4, %arg2, 0, 0, none : (i64, i64, vector<16xi32>) -> vector<16xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<16xi32>, vector<4xi32>, i64, vector<2xf32>, vector<8xbf16>, vector<8xf16>) -> (), sym_name = "rocdl.xdlops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<16xi32>, %arg3: vector<4xi32>, %arg4: i64, %arg5: vector<2xf32>, %arg6: vector<8xbf16>, %arg7: vector<8xf16>):
    %0 = "rocdl.mfma.i32.32x32x16.i8"(%arg4, %arg4, %arg2) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, cbsz = 0 : i32}> : (i64, i64, vector<16xi32>) -> vector<16xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
