#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) with modC and reuse controls.
///
/// Example:
/// ```mlir
/// // WMMA f32 with fp8 inputs and modC/reuse controls.
/// %r = rocdl.wmma.f32.16x16x64.fp8_fp8 %a, %b, %c, modC = none :
///   (vector<16xi32>, vector<16xi32>, vector<8xf32>) -> vector<8xf32>
/// ```
#[mlir::op(
    "rocdl.wmma.f16.16x16x32.f16",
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
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ]),
        "b" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ]),
        "c" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ]),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ])
    )
)]
pub struct wmma_f16_16x16x32_f16<'a> {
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
        accept wmma_f16_16x16x32_f16_written {
            input: r#"func.func @f(%a0: f16, %a1: f16, %a2: f16) {
  %r = "rocdl.wmma.f16.16x16x32.f16"(%a0, %a1, %a2) : (f16, f16, f16) -> f16
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f16, %arg1: f16, %arg2: f16) {
    %0 = rocdl.wmma.f16.16x16x32.f16 %arg0, %arg1, %arg2, modC = none : (f16, f16, f16) -> f16
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16, f16, f16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f16, %arg1: f16, %arg2: f16):
    %0 = "rocdl.wmma.f16.16x16x32.f16"(%arg0, %arg1, %arg2) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (f16, f16, f16) -> f16
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
