#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.create`: creates an async runtime token or value
///
/// The `async.runtime.create` operation creates an async dialect token or
/// value. Tokens and values are created in the non-ready state.
#[mlir::op(
    "async.runtime.create",
    format = "attr-dict `:` type($result)",
    results(result),
    types("result" = Tp::Or(&[
        Tp::Dialect("async.value"),
        Tp::Dialect("async.token")
    ]))
)]
pub struct RuntimeCreateOp<'a> {
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_create_upstream {
            input: r#"func.func @create_token() {
  %0 = async.runtime.create : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @create_token() {
    %0 = async.runtime.create : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "create_token"}> ({
    %0 = "async.runtime.create"() : () -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
