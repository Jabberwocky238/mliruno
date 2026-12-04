#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.swmmac.i32.16x16x128.iu8",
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
        },
        "clamp" = C::Int {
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
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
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
pub struct swmmac_i32_16x16x128_iu8<'a> {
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
    #[attr(int = "i1", default = "0")]
    pub clamp: Option<Attribute<'a>>,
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
        accept swmmac_i32_16x16x128_iu8_written {
            input: r#"func.func @f(%a0: i32, %a1: i32, %a2: i32, %a3: i32) {
  %r = "rocdl.swmmac.i32.16x16x128.iu8"(%a0, %a1, %a2, %a3) : (i32, i32, i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
    %0 = rocdl.swmmac.i32.16x16x128.iu8 %arg0, %arg1, %arg2, %arg3 : (i32, i32, i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    %0 = "rocdl.swmmac.i32.16x16x128.iu8"(%arg0, %arg1, %arg2, %arg3) <{clamp = false, reuseA = false, reuseB = false, signA = false, signB = false}> : (i32, i32, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
