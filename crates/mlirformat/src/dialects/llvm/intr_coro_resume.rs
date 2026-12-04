#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.coro.resume",
    format = "$handle attr-dict `:` qualified(type($handle))",
    types("handle" = Tp::Dialect("llvm.ptr"))
)]
pub struct CoroResumeOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_coro_resume_written {
            input: r#"func.func @f(%a0: !llvm.ptr) {
  "llvm.intr.coro.resume"(%a0) : (!llvm.ptr) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    llvm.intr.coro.resume %arg0 : !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.intr.coro.resume"(%arg0) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
