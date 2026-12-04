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
    "rocdl.wmma.f32.16x16x16.f16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    types(
        "a" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ]),
        "b" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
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
pub struct wmma_f32_16x16x16_f16<'a> {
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
        accept wmma_f32_16x16x16_f16_doc {
            input: r#"func.func @f(%a: vector<16xf16>, %b: vector<16xf16>, %c: vector<8xf32>) {
  // WMMA with f16 inputs and f32 accumulator.
  %r = rocdl.wmma.f32.16x16x16.f16 %a, %b, %c :
    (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<16xf16>, %arg1: vector<16xf16>, %arg2: vector<8xf32>) {
    %0 = rocdl.wmma.f32.16x16x16.f16 %arg0, %arg1, %arg2 : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<16xf16>, %arg1: vector<16xf16>, %arg2: vector<8xf32>):
    %0 = "rocdl.wmma.f32.16x16x16.f16"(%arg0, %arg1, %arg2) : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
