#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.eqz`: Check if the given value is equal to zero
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.eqz %b : i64 -> i32
/// ```
#[mlir::op(
    "wasmssa.eqz",
    format = "$input`:` type($input) `->` type($result) attr-dict",
    results(result),
    kinds(results = [K::Integer]),
    types(
        "input" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "result" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct EqzOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept eqz_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "wasmssa.eqz"(%a0) : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = wasmssa.eqz %arg0 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "wasmssa.eqz"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
