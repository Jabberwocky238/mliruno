#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.await_and_resume`: awaits the async operand and resumes the coroutine
///
/// The `async.runtime.await_and_resume` operation awaits for the operand to
/// become available or error and resumes the coroutine on a thread managed by
/// the runtime.
#[mlir::op(
    "async.runtime.await_and_resume",
    format = "$operand `,` $handle attr-dict `:` type($operand)",
    types(
        "operand" = Tp::Or(&[
            Tp::Dialect("async.value"),
            Tp::Dialect("async.token"),
            Tp::Dialect("async.group")
        ]),
        "handle" = Tp::Dialect("async.coro.handle")
    )
)]
pub struct RuntimeAwaitAndResumeOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_await_and_resume_upstream {
            input: r#"func.func @await_and_resume_token(%arg0: !async.token,
                             %arg1: !async.coro.handle) {
  async.runtime.await_and_resume %arg0, %arg1 : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @await_and_resume_token(%arg0: !async.token, %arg1: !async.coro.handle) {
    async.runtime.await_and_resume %arg0, %arg1 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token, !async.coro.handle) -> (), sym_name = "await_and_resume_token"}> ({
  ^bb0(%arg0: !async.token, %arg1: !async.coro.handle):
    "async.runtime.await_and_resume"(%arg0, %arg1) : (!async.token, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
