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
    "rocdl.wmma.f32.16x16x64.fp8_fp8",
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
pub struct wmma_f32_16x16x64_fp8_fp8<'a> {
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
        accept wmma_f32_16x16x64_fp8_fp8_doc {
            input: r#"func.func @f(%a: vector<16xi32>, %b: vector<16xi32>, %c: vector<8xf32>) {
  // WMMA f32 with fp8 inputs and modC/reuse controls.
  %r = rocdl.wmma.f32.16x16x64.fp8_fp8 %a, %b, %c, modC = none :
    (vector<16xi32>, vector<16xi32>, vector<8xf32>) -> vector<8xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<16xi32>, %arg1: vector<16xi32>, %arg2: vector<8xf32>) {
    %0 = rocdl.wmma.f32.16x16x64.fp8_fp8 %arg0, %arg1, %arg2, modC = none : (vector<16xi32>, vector<16xi32>, vector<8xf32>) -> vector<8xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xi32>, vector<16xi32>, vector<8xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<16xi32>, %arg1: vector<16xi32>, %arg2: vector<8xf32>):
    %0 = "rocdl.wmma.f32.16x16x64.fp8_fp8"(%arg0, %arg1, %arg2) <{modC = #rocdl<wmma_c_modifier none>, reuseA = false, reuseB = false}> : (vector<16xi32>, vector<16xi32>, vector<8xf32>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
