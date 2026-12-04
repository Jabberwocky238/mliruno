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
    "rocdl.smfmac.f32.32x32x32.fp8.fp8",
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
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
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
pub struct smfmac_f32_32x32x32_fp8_fp8<'a> {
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
    #[dtype(is = "vector<16xf32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept smfmac_f32_32x32x32_fp8_fp8_upstream {
            input: r#"llvm.func @rocdl.smfmac(%arg0 : i32,
                   %arg1 : vector<4 x f16>,
                   %arg2 : vector<8 x f16>,
                   %arg3 : vector<4 x f32>,
                   %arg4 : vector<16 x f32>,
                   %arg7 : vector<2xi32>,
                   %arg8 : vector<4xi32>,
                   %arg13 : vector<8 x i32>) -> vector<4 x f32> {
  %index = llvm.mlir.constant(42 : i32) : i32
  %r0 = rocdl.smfmac.f32.16x16x32.f16 %arg1, %arg2, %arg3, %index, 0, 0 :
                                (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
  %r13 = rocdl.smfmac.f32.32x32x32.fp8.fp8 %arg7, %arg8, %arg4, %index, 0, 0 :
                                (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
  llvm.return %r0 : vector<4 x f32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.smfmac(%arg0: i32, %arg1: vector<4xf16>, %arg2: vector<8xf16>, %arg3: vector<4xf32>, %arg4: vector<16xf32>, %arg5: vector<2xi32>, %arg6: vector<4xi32>, %arg7: vector<8xi32>) -> vector<4xf32> {
    %0 = llvm.mlir.constant(42 : i32) : i32
    %1 = rocdl.smfmac.f32.16x16x32.f16 %arg1, %arg2, %arg3, %0, 0, 0 : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %2 = rocdl.smfmac.f32.32x32x32.fp8.fp8 %arg5, %arg6, %arg4, %0, 0, 0 : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    llvm.return %1 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xf32> (i32, vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<16xf32>, vector<2xi32>, vector<4xi32>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.smfmac", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<4xf16>, %arg2: vector<8xf16>, %arg3: vector<4xf32>, %arg4: vector<16xf32>, %arg5: vector<2xi32>, %arg6: vector<4xi32>, %arg7: vector<8xi32>):
    %0 = "llvm.mlir.constant"() <{value = 42 : i32}> : () -> i32
    %1 = "rocdl.smfmac.f32.16x16x32.f16"(%arg1, %arg2, %arg3, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
    %2 = "rocdl.smfmac.f32.32x32x32.fp8.fp8"(%arg5, %arg6, %arg4, %0) <{abid = 0 : i32, cbsz = 0 : i32}> : (vector<2xi32>, vector<4xi32>, vector<16xf32>, i32) -> vector<16xf32>
    "llvm.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
