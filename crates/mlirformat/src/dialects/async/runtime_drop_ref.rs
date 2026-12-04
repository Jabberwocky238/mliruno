#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.drop_ref`: drops a reference to async value
///
/// The `async.runtime.drop_ref` operation drops a reference(s) to async value
/// (token, value or group).
#[mlir::op(
    "async.runtime.drop_ref",
    format = "$operand attr-dict `:` type($operand)",
    ods("count" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: Some(1),
        cases: None
    }),
    types("operand" = Tp::Or(&[
        Tp::Dialect("async.value"),
        Tp::Dialect("async.token"),
        Tp::Dialect("async.group")
    ]))
)]
pub struct RuntimeDropRefOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[attr(int = "i64")]
    pub count: Attribute<'a>,
    pub operand_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_drop_ref_accept_0 {
            input: r#"func.func @reference_counting(%arg0: !async.token) {
  async.runtime.add_ref %arg0 {count = 2 : i64} : !async.token

  async.runtime.drop_ref %arg0 {count = 1 : i64} : !async.token

  return
}
"#,
            custom: r#"module {
  func.func @reference_counting(%arg0: !async.token) {
    async.runtime.add_ref %arg0 {count = 2 : i64} : !async.token
    async.runtime.drop_ref %arg0 {count = 1 : i64} : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "reference_counting"}> ({
  ^bb0(%arg0: !async.token):
    "async.runtime.add_ref"(%arg0) <{count = 2 : i64}> : (!async.token) -> ()
    "async.runtime.drop_ref"(%arg0) <{count = 1 : i64}> : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
