#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.expect.with.probability",
    format = "$val `,` $expected `,` $prob attr-dict `:` type($val)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("prob" = C::Float(64)),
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
    ),
    matches("all of {val, expected, res} have same type" = Same(
        What::Type,
        &[
            "val",
            "expected",
            "res"
        ]
    ))
)]
pub struct ExpectWithProbabilityOp<'a> {
    #[slot(res)]
    pub val: ValueId,
    #[slot(res)]
    pub expected: ValueId,
    #[attr(int = "f64")]
    pub prob: Attribute<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_expect_with_probability_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "llvm.intr.expect.with.probability"(%a0, %a1) <{prob = 0.0 : f64}> : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = llvm.intr.expect.with.probability %arg0, %arg1, 0.000000e+00 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.intr.expect.with.probability"(%arg0, %arg1) <{prob = 0.000000e+00 : f64}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
