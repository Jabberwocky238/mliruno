#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.set_error`: switches token or value to error state
///
/// The `async.runtime.set_error` operation switches async token or value
/// state to error.
#[mlir::op(
    "async.runtime.set_error",
    format = "$operand attr-dict `:` type($operand)",
    types("operand" = Tp::Or(&[
        Tp::Dialect("async.value"),
        Tp::Dialect("async.token")
    ]))
)]
pub struct RuntimeSetErrorOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_set_error_upstream {
            input: r#"func.func @set_token_error(%arg0: !async.token) {
  async.runtime.set_error %arg0 : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @set_token_error(%arg0: !async.token) {
    async.runtime.set_error %arg0 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "set_token_error"}> ({
  ^bb0(%arg0: !async.token):
    "async.runtime.set_error"(%arg0) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
