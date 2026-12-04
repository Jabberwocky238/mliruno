#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.extend_i32_s`: Sign extend i32 to i64.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.extend_i32_s %b to i64
/// ```
#[mlir::op(
    "wasmssa.extend_i32_s",
    format = "$input `to` type($result) attr-dict",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    ),
    types(
        "input" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "result" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct ExtendSI32Op<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i64)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extend_i32_s_doc {
            input: r#"func.func @f(%b: i32) {
  %a = wasmssa.extend_i32_s %b to i64
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = wasmssa.extend_i32_s %arg0 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "wasmssa.extend_i32_s"(%arg0) : (i32) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
