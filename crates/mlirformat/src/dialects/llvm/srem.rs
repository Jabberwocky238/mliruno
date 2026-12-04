#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.srem",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct SRemOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept srem_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "llvm.srem"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = llvm.srem %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.srem"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
