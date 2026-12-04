#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.return`: Async function return operation
///
/// The `async.return` is a special terminator operation for Async function.
///
/// Example:
///
/// ```mlir
/// async.func @foo() : !async.token {
///   return
/// }
/// ```
#[mlir::op(
    "async.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [FuncOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct ReturnOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify return_reject_verify_0 {
            input: r#"async.func @wrong_async_func_return_type(%arg0: f32) -> (!async.token, !async.value<i32>) {
  return %arg0 : f32
}
"#,
            error: r#"'async.return' op operand types do not match the types returned from the parent FuncOp"#,
        }
        reject_verify return_cover_0 {
            input: r#""builtin.module"() ({
  "async.func"() <{function_type = (f32) -> (!async.token, !async.value<i32>), sym_name = "wrong_async_func_return_type"}> ({
  ^bb0(%arg0: f32):
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'async.return' op operand types do not match the types returned from the parent FuncOp"#,
        }
    }
}
