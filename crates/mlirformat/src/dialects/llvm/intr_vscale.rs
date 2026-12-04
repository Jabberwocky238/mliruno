#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vscale",
    results(res)
)]
pub struct vscale<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vscale_written {
            input: r#"func.func @f() {
  %r = "llvm.intr.vscale"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = "llvm.intr.vscale"() : () -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "llvm.intr.vscale"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
