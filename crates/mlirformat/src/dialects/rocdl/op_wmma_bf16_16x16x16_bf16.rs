#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) with output operand selection.
///
/// Example:
/// ```mlir
/// // WMMA f16 with opsel control.
/// %r = rocdl.wmma.f16.16x16x16.f16 %a, %b, %c {opsel = false} :
///   (vector<16xf16>, vector<16xf16>, vector<16xf16>) -> vector<16xf16>
/// ```
#[mlir::op(
    "rocdl.wmma.bf16.16x16x16.bf16",
    format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    ods("opsel" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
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
            Tp::Int(
                None,
                None
            ),
            Tp::Elem(&Tp::Int(
                None,
                None
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Elem(&Tp::Int(
                None,
                None
            ))
        ])
    )
)]
pub struct wmma_bf16_16x16x16_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i1", default = "0")]
    pub opsel: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_bf16_16x16x16_bf16_written {
            input: r#"func.func @f(%a0: i32, %a1: i32, %a2: i32) {
  %r = "rocdl.wmma.bf16.16x16x16.bf16"(%a0, %a1, %a2) : (i32, i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32, %arg2: i32) {
    %0 = rocdl.wmma.bf16.16x16x16.bf16 %arg0, %arg1, %arg2 : (i32, i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    %0 = "rocdl.wmma.bf16.16x16x16.bf16"(%arg0, %arg1, %arg2) <{opsel = false}> : (i32, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
