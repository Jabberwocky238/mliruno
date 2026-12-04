#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.suspend`: suspends the coroutine
///
/// The `async.coro.suspend` suspends the coroutine and transfers control to the
/// `suspend` successor. If suspended coroutine later resumed it will transfer
/// control to the `resume` successor. If it is destroyed it will transfer
/// control to the the `cleanup` successor.
///
/// In switched-resume lowering coroutine can be already in resumed state when
/// suspend operation is called, in this case control will be transferred to the
/// `resume` successor skipping the `suspend` successor.
#[mlir::op(
    "async.coro.suspend",
    format = "$state `,` $suspendDest `,` $resumeDest `,` $cleanupDest attr-dict",
    traits(IsTerminator),
    types("state" = Tp::Dialect("async.coro.state"))
)]
pub struct CoroSuspendOp<'a> {
    #[slot(state_ty)]
    pub state: ValueId,
    #[successor(name = "suspendDest")]
    pub suspend_dest: BlockId,
    #[successor(name = "resumeDest")]
    pub resume_dest: BlockId,
    #[successor(name = "cleanupDest")]
    pub cleanup_dest: BlockId,
    #[dtype(is = "!async.coro.state")]
    pub state_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept coro_suspend_accept_0 {
            input: r#"func.func @coro_id() {
  %0 = async.coro.id
  return
}

func.func @coro_begin() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  return
}

func.func @coro_free() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  async.coro.free %0, %1
  return
}

func.func @coro_end() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  async.coro.end %1
  return
}

func.func @coro_save() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  %2 = async.coro.save %1
  return
}

func.func @coro_suspend() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  %2 = async.coro.save %1

  async.coro.suspend %2, ^suspend, ^resume, ^cleanup
^resume:
  return { coro.resume }
^cleanup:
  return { coro.cleanup }
^suspend:
  return { coro.suspend }
}
"#,
            custom: r#"module {
  func.func @coro_id() {
    %0 = async.coro.id
    return
  }
  func.func @coro_begin() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    return
  }
  func.func @coro_free() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    async.coro.free %0, %1
    return
  }
  func.func @coro_end() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    async.coro.end %1
    return
  }
  func.func @coro_save() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    %2 = async.coro.save %1
    return
  }
  func.func @coro_suspend() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    %2 = async.coro.save %1
    async.coro.suspend %2, ^bb3, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    return {coro.resume}
  ^bb2:  // pred: ^bb0
    return {coro.cleanup}
  ^bb3:  // pred: ^bb0
    return {coro.suspend}
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "coro_id"}> ({
    %12 = "async.coro.id"() : () -> !async.coro.id
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_begin"}> ({
    %10 = "async.coro.id"() : () -> !async.coro.id
    %11 = "async.coro.begin"(%10) : (!async.coro.id) -> !async.coro.handle
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_free"}> ({
    %8 = "async.coro.id"() : () -> !async.coro.id
    %9 = "async.coro.begin"(%8) : (!async.coro.id) -> !async.coro.handle
    "async.coro.free"(%8, %9) : (!async.coro.id, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_end"}> ({
    %6 = "async.coro.id"() : () -> !async.coro.id
    %7 = "async.coro.begin"(%6) : (!async.coro.id) -> !async.coro.handle
    "async.coro.end"(%7) : (!async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_save"}> ({
    %3 = "async.coro.id"() : () -> !async.coro.id
    %4 = "async.coro.begin"(%3) : (!async.coro.id) -> !async.coro.handle
    %5 = "async.coro.save"(%4) : (!async.coro.handle) -> !async.coro.state
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_suspend"}> ({
    %0 = "async.coro.id"() : () -> !async.coro.id
    %1 = "async.coro.begin"(%0) : (!async.coro.id) -> !async.coro.handle
    %2 = "async.coro.save"(%1) : (!async.coro.handle) -> !async.coro.state
    "async.coro.suspend"(%2)[^bb3, ^bb1, ^bb2] : (!async.coro.state) -> ()
  ^bb1:  // pred: ^bb0
    "func.return"() {coro.resume} : () -> ()
  ^bb2:  // pred: ^bb0
    "func.return"() {coro.cleanup} : () -> ()
  ^bb3:  // pred: ^bb0
    "func.return"() {coro.suspend} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept coro_suspend_accept_1 {
            input: r#"func.func @coro_id() -> !async.coro.id {
  %0 = async.coro.id
  return %0 : !async.coro.id
}

func.func @coro_handle(%arg0: !async.coro.id) -> !async.coro.handle {
  %0 = async.coro.begin %arg0
  return %0 : !async.coro.handle
}

func.func @coro_free(%arg0: !async.coro.id, %arg1: !async.coro.handle) {
  async.coro.free %arg0, %arg1
  return
}

func.func @coro_end(%arg0: !async.coro.handle) {
  async.coro.end %arg0
  return
}

func.func @coro_save(%arg0: !async.coro.handle) -> !async.coro.state {
  %0 = async.coro.save %arg0
  return %0 : !async.coro.state
}

func.func @coro_suspend(%arg0: !async.coro.state) {
  async.coro.suspend %arg0, ^suspend, ^resume, ^cleanup
^resume:
  return { coro.resume }
^cleanup:
  return { coro.cleanup }
^suspend:
  return { coro.suspend }
}
"#,
            custom: r#"module {
  func.func @coro_id() -> !async.coro.id {
    %0 = async.coro.id
    return %0 : !async.coro.id
  }
  func.func @coro_handle(%arg0: !async.coro.id) -> !async.coro.handle {
    %0 = async.coro.begin %arg0
    return %0 : !async.coro.handle
  }
  func.func @coro_free(%arg0: !async.coro.id, %arg1: !async.coro.handle) {
    async.coro.free %arg0, %arg1
    return
  }
  func.func @coro_end(%arg0: !async.coro.handle) {
    async.coro.end %arg0
    return
  }
  func.func @coro_save(%arg0: !async.coro.handle) -> !async.coro.state {
    %0 = async.coro.save %arg0
    return %0 : !async.coro.state
  }
  func.func @coro_suspend(%arg0: !async.coro.state) {
    async.coro.suspend %arg0, ^bb3, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    return {coro.resume}
  ^bb2:  // pred: ^bb0
    return {coro.cleanup}
  ^bb3:  // pred: ^bb0
    return {coro.suspend}
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !async.coro.id, sym_name = "coro_id"}> ({
    %2 = "async.coro.id"() : () -> !async.coro.id
    "func.return"(%2) : (!async.coro.id) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.id) -> !async.coro.handle, sym_name = "coro_handle"}> ({
  ^bb0(%arg5: !async.coro.id):
    %1 = "async.coro.begin"(%arg5) : (!async.coro.id) -> !async.coro.handle
    "func.return"(%1) : (!async.coro.handle) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.id, !async.coro.handle) -> (), sym_name = "coro_free"}> ({
  ^bb0(%arg3: !async.coro.id, %arg4: !async.coro.handle):
    "async.coro.free"(%arg3, %arg4) : (!async.coro.id, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.handle) -> (), sym_name = "coro_end"}> ({
  ^bb0(%arg2: !async.coro.handle):
    "async.coro.end"(%arg2) : (!async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.handle) -> !async.coro.state, sym_name = "coro_save"}> ({
  ^bb0(%arg1: !async.coro.handle):
    %0 = "async.coro.save"(%arg1) : (!async.coro.handle) -> !async.coro.state
    "func.return"(%0) : (!async.coro.state) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.state) -> (), sym_name = "coro_suspend"}> ({
  ^bb0(%arg0: !async.coro.state):
    "async.coro.suspend"(%arg0)[^bb3, ^bb1, ^bb2] : (!async.coro.state) -> ()
  ^bb1:  // pred: ^bb0
    "func.return"() {coro.resume} : () -> ()
  ^bb2:  // pred: ^bb0
    "func.return"() {coro.cleanup} : () -> ()
  ^bb3:  // pred: ^bb0
    "func.return"() {coro.suspend} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
