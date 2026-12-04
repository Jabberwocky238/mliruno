#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.resume`: resumes the coroutine on a thread managed by the runtime
///
/// The `async.runtime.resume` operation resumes the coroutine on a thread
/// managed by the runtime.
#[mlir::op(
    "async.runtime.resume",
    format = "$handle attr-dict",
    types("handle" = Tp::Dialect("async.coro.handle"))
)]
pub struct RuntimeResumeOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_resume_upstream {
            input: r#"func.func @resume(%arg0: !async.coro.handle) {
  async.runtime.resume %arg0
  return
}
"#,
            custom: r#"module {
  func.func @resume(%arg0: !async.coro.handle) {
    async.runtime.resume %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.coro.handle) -> (), sym_name = "resume"}> ({
  ^bb0(%arg0: !async.coro.handle):
    "async.runtime.resume"(%arg0) : (!async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
