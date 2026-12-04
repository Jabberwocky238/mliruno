#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.swmmac.f16.16x16x64.f16",
    format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type($a $b $c $index, $res)",
    results(res),
    ods(
        "signA" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "signB" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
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
    kinds(operands = [
        K::Any,
        K::Any,
        K::Any,
        K::Integer
    ]),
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
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ])
    )
)]
pub struct swmmac_f16_16x16x64_f16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[attr(name = "signA", int = "i1", default = "0")]
    pub sign_a: Option<Attribute<'a>>,
    #[attr(name = "signB", int = "i1", default = "0")]
    pub sign_b: Option<Attribute<'a>>,
    #[attr(name = "reuseA", int = "i1", default = "0")]
    pub reuse_a: Option<Attribute<'a>>,
    #[attr(name = "reuseB", int = "i1", default = "0")]
    pub reuse_b: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept swmmac_f16_16x16x64_f16_written {
            input: r#"func.func @f(%a0: f16, %a1: f16, %a2: f16, %a3: i32) {
  %r = "rocdl.swmmac.f16.16x16x64.f16"(%a0, %a1, %a2, %a3) : (f16, f16, f16, i32) -> f16
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f16, %arg1: f16, %arg2: f16, %arg3: i32) {
    %0 = rocdl.swmmac.f16.16x16x64.f16 %arg0, %arg1, %arg2, %arg3 : (f16, f16, f16, i32) -> f16
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16, f16, f16, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f16, %arg1: f16, %arg2: f16, %arg3: i32):
    %0 = "rocdl.swmmac.f16.16x16x64.f16"(%arg0, %arg1, %arg2, %arg3) <{reuseA = false, reuseB = false, signA = false, signB = false}> : (f16, f16, f16, i32) -> f16
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
