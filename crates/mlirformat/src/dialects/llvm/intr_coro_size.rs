#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.size",
    format = "attr-dict `:` type($res)",
    results(res)
)]
pub struct CoroSizeOp<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_size_written {
            input: r#"func.func @f() {
  %r = "llvm.intr.coro.size"() : () -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = llvm.intr.coro.size : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "llvm.intr.coro.size"() : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
