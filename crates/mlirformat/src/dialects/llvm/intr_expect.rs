#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.expect",
    format = "$val `,` $expected attr-dict `:` type($val)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    kinds(operands = [
        K::Integer,
        K::Integer
    ]),
    types(
        "val" = Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        "expected" = Tp::Int(
            None,
            Some(Sign::Signless)
        )
    )
)]
pub struct ExpectOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    #[slot(res)]
    pub expected: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_expect_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "llvm.intr.expect"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = llvm.intr.expect %arg0, %arg1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.intr.expect"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
