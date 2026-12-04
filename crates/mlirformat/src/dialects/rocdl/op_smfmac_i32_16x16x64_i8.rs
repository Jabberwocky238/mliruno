#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Sparse matrix fused multiply-accumulate (SMFMAC) intrinsic with 2:4
/// structured sparsity. The `index` operand provides the sparsity metadata,
/// and `cbsz`/`abid` control broadcast modes.
///
/// Example:
/// ```mlir
/// // SMFMAC with f16 inputs.
/// %r0 = rocdl.smfmac.f32.16x16x32.f16 %a0, %b0, %c0, %idx, 0, 0 :
///   (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
///
/// // SMFMAC with bf16 inputs.
/// %r1 = rocdl.smfmac.f32.16x16x32.bf16 %a1, %b1, %c0, %idx, 0, 0 :
///   (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
///
/// // SMFMAC with i8 inputs and i32 accumulator.
/// %r2 = rocdl.smfmac.i32.16x16x64.i8 %a2, %b2, %c2, %idx, 0, 0 :
///   (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>
///
/// // SMFMAC with fp8 inputs.
/// %r3 = rocdl.smfmac.f32.16x16x64.fp8.fp8 %a2, %b2, %c0, %idx, 0, 0 :
///   (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
/// ```
#[mlir::op(
    "rocdl.smfmac.i32.16x16x64.i8",
    format = "$a `,` $b `,` $c `,` $index `,` $cbsz `,` $abid attr-dict `:` functional-type($a $b $c $index, $res)",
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
        }
    ),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "b" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "c" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ])
    )
)]
pub struct smfmac_i32_16x16x64_i8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'a>,
    #[attr(int = "i32")]
    pub abid: Attribute<'a>,
    #[dtype(is = "vector<2xi32>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept smfmac_i32_16x16x64_i8_doc {
            input: r#"func.func @f(%a0: vector<4xf16>, %b0: vector<8xf16>, %c0: vector<4xf32>, %idx: i32, %a1: vector<4xi16>, %b1: vector<8xi16>, %a2: vector<2xi32>, %b2: vector<4xi32>, %c2: vector<4xi32>) {
  // SMFMAC with f16 inputs.
  %r0 = rocdl.smfmac.f32.16x16x32.f16 %a0, %b0, %c0, %idx, 0, 0 :
    (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>

  // SMFMAC with bf16 inputs.
  %r1 = rocdl.smfmac.f32.16x16x32.bf16 %a1, %b1, %c0, %idx, 0, 0 :
    (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>

  // SMFMAC with i8 inputs and i32 accumulator.
  %r2 = rocdl.smfmac.i32.16x16x64.i8 %a2, %b2, %c2, %idx, 0, 0 :
    (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>

  // SMFMAC with fp8 inputs.
  %r3 = rocdl.smfmac.f32.16x16x64.fp8.fp8 %a2, %b2, %c0, %idx, 0, 0 :
    (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: i32, %arg4: vector<4xi16>, %arg5: vector<8xi16>, %arg6: vector<2xi32>, %arg7: vector<4xi32>, %arg8: vector<4xi32>) {
    %0 = rocdl.smfmac.f32.16x16x32.f16 %arg0, %arg1, %arg2, %arg3, 0, 0 : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %1 = rocdl.smfmac.f32.16x16x32.bf16 %arg4, %arg5, %arg2, %arg3, 0, 0 : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
    %2 = rocdl.smfmac.i32.16x16x64.i8 %arg6, %arg7, %arg8, %arg3, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %3 = rocdl.smfmac.f32.16x16x64.fp8.fp8 %arg6, %arg7, %arg2, %arg3, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32, vector<4xi16>, vector<8xi16>, vector<2xi32>, vector<4xi32>, vector<4xi32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: i32, %arg4: vector<4xi16>, %arg5: vector<8xi16>, %arg6: vector<2xi32>, %arg7: vector<4xi32>, %arg8: vector<4xi32>):
    %0 = "rocdl.smfmac.f32.16x16x32.f16"(%arg0, %arg1, %arg2, %arg3) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %1 = "rocdl.smfmac.f32.16x16x32.bf16"(%arg4, %arg5, %arg2, %arg3) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
    %2 = "rocdl.smfmac.i32.16x16x64.i8"(%arg6, %arg7, %arg8, %arg3) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>
    %3 = "rocdl.smfmac.f32.16x16x64.fp8.fp8"(%arg6, %arg7, %arg2, %arg3) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
