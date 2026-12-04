#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.await`: blocks the caller thread until the operand becomes available
///
/// The `async.runtime.await` operation blocks the caller thread until the
/// operand becomes available or error.
#[mlir::op(
    "async.runtime.await",
    format = "$operand attr-dict `:` type($operand)",
    types("operand" = Tp::Or(&[
        Tp::Dialect("async.value"),
        Tp::Dialect("async.token"),
        Tp::Dialect("async.group")
    ]))
)]
pub struct RuntimeAwaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_await_accept_0 {
            input: r#"func.func @token_await(%arg0: !async.token) {
  async.runtime.await %arg0 : !async.token
  return
}

func.func @group_await(%arg0: !async.group) {
  async.runtime.await %arg0 : !async.group
  return
}

func.func @add_token_to_group(%arg0: !async.group, %arg1: !async.token) {
  async.runtime.add_to_group %arg1, %arg0 : !async.token
  return
}

func.func @value_load(%arg0: !async.value<f32>) {
  %0 = async.runtime.load %arg0 : !async.value<f32>
  return
}

func.func @error_check(%arg0: !async.token) {
  %0 = async.runtime.is_error %arg0 : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @token_await(%arg0: !async.token) {
    async.runtime.await %arg0 : !async.token
    return
  }
  func.func @group_await(%arg0: !async.group) {
    async.runtime.await %arg0 : !async.group
    return
  }
  func.func @add_token_to_group(%arg0: !async.group, %arg1: !async.token) {
    %0 = async.runtime.add_to_group %arg1, %arg0 : !async.token
    return
  }
  func.func @value_load(%arg0: !async.value<f32>) {
    %0 = async.runtime.load %arg0 : <f32>
    return
  }
  func.func @error_check(%arg0: !async.token) {
    %0 = async.runtime.is_error %arg0 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "token_await"}> ({
  ^bb0(%arg5: !async.token):
    "async.runtime.await"(%arg5) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.group) -> (), sym_name = "group_await"}> ({
  ^bb0(%arg4: !async.group):
    "async.runtime.await"(%arg4) : (!async.group) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.group, !async.token) -> (), sym_name = "add_token_to_group"}> ({
  ^bb0(%arg2: !async.group, %arg3: !async.token):
    %2 = "async.runtime.add_to_group"(%arg3, %arg2) : (!async.token, !async.group) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> (), sym_name = "value_load"}> ({
  ^bb0(%arg1: !async.value<f32>):
    %1 = "async.runtime.load"(%arg1) : (!async.value<f32>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "error_check"}> ({
  ^bb0(%arg0: !async.token):
    %0 = "async.runtime.is_error"(%arg0) : (!async.token) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
