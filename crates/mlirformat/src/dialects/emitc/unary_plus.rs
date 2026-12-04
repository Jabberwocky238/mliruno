#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.unary_plus`: Unary plus operation
///
/// With the `emitc.unary_plus` operation the unary operator + (plus) can be
/// applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.unary_plus %arg0 : (i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v2 = +v1;
/// ```
#[mlir::op(
    "emitc.unary_plus",
    format = "$operand attr-dict `:` functional-type($operand, $result)",
    results(result)
)]
pub struct UnaryPlusOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unary_plus_accept_0 {
            input: r#"func.func @unary(%arg0: i32) -> () {
  %0 = emitc.unary_minus %arg0 : (i32) -> i32
  %1 = emitc.unary_plus %arg0 : (i32) -> i32

  return
}
"#,
            custom: r#"module {
  func.func @unary(%arg0: i32) {
    %0 = emitc.unary_minus %arg0 : (i32) -> i32
    %1 = emitc.unary_plus %arg0 : (i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "unary"}> ({
  ^bb0(%arg0: i32):
    %0 = "emitc.unary_minus"(%arg0) : (i32) -> i32
    %1 = "emitc.unary_plus"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
