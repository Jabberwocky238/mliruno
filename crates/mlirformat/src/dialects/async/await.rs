#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.await`: waits for the argument to become ready
///
/// The `async.await` operation waits until the argument becomes ready, and for
/// the `async.value` arguments it unwraps the underlying value
///
/// Example:
///
/// ```mlir
/// %0 = ... : !async.token
/// async.await %0 : !async.token
///
/// %1 = ... : !async.value<f32>
/// %2 = async.await %1 : !async.value<f32>
/// ```
#[mlir::op(
    "async.await",
    format = "$operand `:` custom<AwaitResultType>(type($operand), type($result)) attr-dict",
    results(result),
    types(
        "operand" = Tp::Or(&[
            Tp::Dialect("async.value"),
            Tp::Dialect("async.token")
        ]),
        "result" = Tp::Not(&Tp::Token)
    )
)]
pub struct AwaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept await_accept_0 {
            input: r#"async.func @async_func_await(%arg0: f32, %arg1: !async.value<f32>)
              -> !async.token {
  %0 = async.await %arg1 : !async.value<f32>
  return
}
"#,
            custom: r#"module {
  async.func @async_func_await(%arg0: f32, %arg1: !async.value<f32>) -> !async.token {
    %0 = await %arg1 : !async.value<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = (f32, !async.value<f32>) -> !async.token, sym_name = "async_func_await"}> ({
  ^bb0(%arg0: f32, %arg1: !async.value<f32>):
    %0 = "async.await"(%arg1) : (!async.value<f32>) -> f32
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept await_accept_1 {
            input: r#"func.func @execute_assertion(%arg0: i1) {
  %token = async.execute {
    cf.assert %arg0, "error"
    async.yield
  }
  async.await %token : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @execute_assertion(%arg0: i1) {
    %token = async.execute {
      cf.assert %arg0, "error"
      async.yield
    }
    async.await %token : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "execute_assertion"}> ({
  ^bb0(%arg0: i1):
    %0 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "cf.assert"(%arg0) <{msg = "error"}> : (i1) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept await_accept_2 {
            input: r#"func.func @execute_and_return_f32() -> f32 {
  %token, %result = async.execute -> !async.value<f32> {
    %c0 = arith.constant 123.0 : f32
    async.yield %c0 : f32
  }

  %0 = async.await %result : !async.value<f32>

  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @execute_and_return_f32() -> f32 {
    %token, %bodyResults = async.execute -> !async.value<f32> {
      %cst = arith.constant 1.230000e+02 : f32
      async.yield %cst : f32
    }
    %0 = async.await %bodyResults : !async.value<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "execute_and_return_f32"}> ({
    %0:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %2 = "arith.constant"() <{value = 1.230000e+02 : f32}> : () -> f32
      "async.yield"(%2) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    %1 = "async.await"(%0#1) : (!async.value<f32>) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify await_reject_verify_3 {
            input: r#"func.func @wrong_async_await_arg_type(%arg0: f32) {
  async.await %arg0 : f32
}
"#,
            error: r#"'async.await' op operand #0 must be async value type or async token type, but got 'f32'"#,
        }
        reject_verify await_reject_verify_4 {
            input: r#"func.func @wrong_async_await_result_type(%arg0: !async.value<f32>) {
  %0 = "async.await"(%arg0): (!async.value<f32>) -> f64
}
"#,
            error: r#"'async.await' op result type 'f64' does not match async value type 'f32'"#,
        }
    }
}
