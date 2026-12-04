#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) intrinsic.
///
/// Example:
/// ```mlir
/// // WMMA with f16 inputs and f32 accumulator.
/// %r = rocdl.wmma.f32.16x16x16.f16 %a, %b, %c :
///   (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
/// ```
#[mlir::op(
    "rocdl.wmma.f32.16x16x16.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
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
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ])
    )
)]
pub struct wmma_f32_16x16x16_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_f32_16x16x16_bf16_upstream {
            input: r#"llvm.func @rocdl.wmma(%arg0 : vector<8xf32>, %arg1 : vector<16 x f16>, %arg2 : vector<16 x i16>, %arg3 : vector<8 x i32>,
                      %arg4 : vector<2xi32>, %arg5 : vector<4xi32>, %arg6 : vector<4xf32>, %arg7 : vector<8xf16>, %arg8 : vector<8xi16>,
                      %arg14 : vector<64xi32>, %arg15 : vector<64xf16>, %arg16 : vector<16xbf16>, %arg17 : vector<32xbf16>) -> vector<8xf32> {
  %r0 = rocdl.wmma.f32.16x16x16.f16 %arg1, %arg1, %arg0 : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
  %r8 = rocdl.wmma.f32.16x16x16.bf16 %arg2, %arg2, %arg6 : (vector<16xi16>, vector<16xi16>, vector<4xf32>) -> vector<4xf32>
  llvm.return %r0 : vector<8xf32>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.wmma(%arg0: vector<8xf32>, %arg1: vector<16xf16>, %arg2: vector<16xi16>, %arg3: vector<8xi32>, %arg4: vector<2xi32>, %arg5: vector<4xi32>, %arg6: vector<4xf32>, %arg7: vector<8xf16>, %arg8: vector<8xi16>, %arg9: vector<64xi32>, %arg10: vector<64xf16>, %arg11: vector<16xbf16>, %arg12: vector<32xbf16>) -> vector<8xf32> {
    %0 = rocdl.wmma.f32.16x16x16.f16 %arg1, %arg1, %arg0 : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    %1 = rocdl.wmma.f32.16x16x16.bf16 %arg2, %arg2, %arg6 : (vector<16xi16>, vector<16xi16>, vector<4xf32>) -> vector<4xf32>
    llvm.return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<8xf32>, vector<16xf16>, vector<16xi16>, vector<8xi32>, vector<2xi32>, vector<4xi32>, vector<4xf32>, vector<8xf16>, vector<8xi16>, vector<64xi32>, vector<64xf16>, vector<16xbf16>, vector<32xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.wmma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<16xf16>, %arg2: vector<16xi16>, %arg3: vector<8xi32>, %arg4: vector<2xi32>, %arg5: vector<4xi32>, %arg6: vector<4xf32>, %arg7: vector<8xf16>, %arg8: vector<8xi16>, %arg9: vector<64xi32>, %arg10: vector<64xf16>, %arg11: vector<16xbf16>, %arg12: vector<32xbf16>):
    %0 = "rocdl.wmma.f32.16x16x16.f16"(%arg1, %arg1, %arg0) : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    %1 = "rocdl.wmma.f32.16x16x16.bf16"(%arg2, %arg2, %arg6) : (vector<16xi16>, vector<16xi16>, vector<4xf32>) -> vector<4xf32>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
