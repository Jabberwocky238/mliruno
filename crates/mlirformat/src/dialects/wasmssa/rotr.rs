#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.rotr`: Rotate right.      Consume an integer, and an integer rotate. The first     integer shall be rotated right by N bits, where N is the value of the     second integer.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.rotr %b by %c bits : i64
/// ```
#[mlir::op(
    "wasmssa.rotr",
    format = "$val `by` $bits `bits` `:` type($val) attr-dict",
    results(result),
    types(
        "val" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "bits" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ])
    ),
    matches("all of {val, bits, result} have same type" = Same(
        What::Type,
        &[
            "val",
            "bits",
            "result"
        ]
    ))
)]
pub struct RotrOp<'a> {
    #[slot(result)]
    pub val: ValueId,
    #[slot(result)]
    pub bits: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rotr_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.rotr"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.rotr %arg0 by %arg1 bits : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.rotr"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
