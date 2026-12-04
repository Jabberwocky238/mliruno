#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.debugtrap",
    format = "attr-dict"
)]
pub struct DebugTrap<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_debugtrap_written {
            input: r#"func.func @f() {
  "llvm.intr.debugtrap"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    llvm.intr.debugtrap
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "llvm.intr.debugtrap"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
