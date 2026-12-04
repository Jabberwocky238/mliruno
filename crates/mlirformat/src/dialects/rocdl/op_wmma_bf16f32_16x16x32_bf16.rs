#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) with different C and D types.
///
/// Example:
/// ```mlir
/// // WMMA bf16 output from f32 accumulator with bf16 inputs.
/// %r = rocdl.wmma.bf16f32.16x16x32.bf16 %a, %b, %c, modC = none :
///   (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<16xbf16>
/// ```
#[mlir::op(
    "rocdl.wmma.bf16f32.16x16x32.bf16",
    format = "$a `,` $b `,` $c `,` `modC` `=` $modC attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    ods(
        "modC" = C::Dialect("rocdl.wmma_c_modifier"),
        "reuseA" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "reuseB" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "a" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "b" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "c" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ]),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::BF16),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ])
    )
)]
pub struct wmma_bf16f32_16x16x32_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(name = "modC", dialect = "rocdl<wmma_c_modifier", default = "none")]
    pub mod_c: Option<Attribute<'a>>,
    #[attr(name = "reuseA", int = "i1", default = "0")]
    pub reuse_a: Option<Attribute<'a>>,
    #[attr(name = "reuseB", int = "i1", default = "0")]
    pub reuse_b: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_bf16f32_16x16x32_bf16_doc {
            input: r#"func.func @f(%a: vector<16xbf16>, %b: vector<16xbf16>, %c: vector<8xf32>) {
  // WMMA bf16 output from f32 accumulator with bf16 inputs.
  %r = rocdl.wmma.bf16f32.16x16x32.bf16 %a, %b, %c, modC = none :
    (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<16xbf16>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<16xbf16>, %arg1: vector<16xbf16>, %arg2: vector<8xf32>) {
    %0 = rocdl.wmma.bf16f32.16x16x32.bf16 %arg0, %arg1, %arg2, modC = none : (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<16xbf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<16xbf16>, %arg1: vector<16xbf16>, %arg2: vector<8xf32>):
    %0 = "rocdl.wmma.bf16f32.16x16x32.bf16"(%arg0, %arg1, %arg2) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<16xbf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
