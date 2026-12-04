#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.set_available`: switches token or value to available state
///
/// The `async.runtime.set_available` operation switches async token or value
/// state to available.
#[mlir::op(
    "async.runtime.set_available",
    format = "$operand attr-dict `:` type($operand)",
    types("operand" = Tp::Or(&[
        Tp::Dialect("async.value"),
        Tp::Dialect("async.token")
    ]))
)]
pub struct RuntimeSetAvailableOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_set_available_upstream {
            input: r#"func.func @set_token_available(%arg0: !async.token) {
  async.runtime.set_available %arg0 : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @set_token_available(%arg0: !async.token) {
    async.runtime.set_available %arg0 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "set_token_available"}> ({
  ^bb0(%arg0: !async.token):
    "async.runtime.set_available"(%arg0) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
