#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.bitwise_right_shift`: Bitwise right shift operation
///
/// With the `emitc.bitwise_right_shift` operation the bitwise operator >>
/// (right shift) can be applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v3 = v1 >> v2;
/// ```
#[mlir::op(
    "emitc.bitwise_right_shift",
    format = "$lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)",
    results(result)
)]
pub struct BitwiseRightShiftOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitwise_right_shift_accept_0 {
            input: r#"func.func @bitwise(%arg0: i32, %arg1: i32) -> () {
  %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
  %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
  %2 = emitc.bitwise_not %arg0 : (i32) -> i32
  %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
  %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
  %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32

  return
}
"#,
            custom: r#"module {
  func.func @bitwise(%arg0: i32, %arg1: i32) {
    %0 = emitc.bitwise_and %arg0, %arg1 : (i32, i32) -> i32
    %1 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
    %2 = emitc.bitwise_not %arg0 : (i32) -> i32
    %3 = emitc.bitwise_or %arg0, %arg1 : (i32, i32) -> i32
    %4 = emitc.bitwise_right_shift %arg0, %arg1 : (i32, i32) -> i32
    %5 = emitc.bitwise_xor %arg0, %arg1 : (i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "bitwise"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.bitwise_and"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.bitwise_left_shift"(%arg0, %arg1) : (i32, i32) -> i32
    %2 = "emitc.bitwise_not"(%arg0) : (i32) -> i32
    %3 = "emitc.bitwise_or"(%arg0, %arg1) : (i32, i32) -> i32
    %4 = "emitc.bitwise_right_shift"(%arg0, %arg1) : (i32, i32) -> i32
    %5 = "emitc.bitwise_xor"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
