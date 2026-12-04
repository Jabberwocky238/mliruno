#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.reset`: reset the solver
#[mlir::op(
    "smt.reset",
    format = "attr-dict"
)]
pub struct ResetOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reset_written {
            input: r#"func.func @f() {
  "smt.reset"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    smt.reset
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "smt.reset"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
