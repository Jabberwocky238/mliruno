#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.mul`: Multiplication operation
///
/// With the `emitc.mul` operation the arithmetic operator * (multiplication) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the multiplication operation.
/// %0 = emitc.mul %arg0, %arg1 : (i32, i32) -> i32
/// %1 = emitc.mul %arg2, %arg3 : (f32, f32) -> f32
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// int32_t v5 = v1 * v2;
/// float v6 = v3 * v4;
/// ```
#[mlir::op(
    "emitc.mul",
    format = "$operand0 `,` $operand1 attr-dict `:` functional-type($operand0 $operand1, $result)",
    results(result)
)]
pub struct MulOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mul_accept_0 {
            input: r#"emitc.func @lvalue_variables(%v1: i32, %v2: i32) -> i32 {
  %val = emitc.mul %v1, %v2 : (i32, i32) -> i32
  %variable = "emitc.variable"() {value = #emitc.opaque<"">} : () -> !emitc.lvalue<i32> 
  emitc.assign %val : i32 to %variable : !emitc.lvalue<i32>
  %addr = emitc.address_of %variable : !emitc.lvalue<i32>
  emitc.call @zero (%addr) : (!emitc.ptr<i32>) -> ()
  %updated_val = emitc.load %variable : !emitc.lvalue<i32>
  %neg_one = "emitc.constant"() {value = -1 : i32} : () -> i32
  emitc.assign %neg_one : i32 to %variable : !emitc.lvalue<i32>
  emitc.return %updated_val : i32
}


emitc.func @zero(%arg0: !emitc.ptr<i32>) attributes {specifiers = ["extern"]}
"#,
            custom: r#"module {
  emitc.func @lvalue_variables(%arg0: i32, %arg1: i32) -> i32 {
    %0 = mul %arg0, %arg1 : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    assign %0 : i32 to %1 : <i32>
    %2 = address_of %1 : !emitc.lvalue<i32>
    call @zero(%2) : (!emitc.ptr<i32>) -> ()
    %3 = load %1 : <i32>
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    assign %4 : i32 to %1 : <i32>
    return %3 : i32
  }
  emitc.func @zero(!emitc.ptr<i32>) attributes {specifiers = ["extern"]}
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (i32, i32) -> i32, sym_name = "lvalue_variables"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.mul"(%arg0, %arg1) : (i32, i32) -> i32
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.assign"(%1, %0) : (!emitc.lvalue<i32>, i32) -> ()
    %2 = "emitc.address_of"(%1) : (!emitc.lvalue<i32>) -> !emitc.ptr<i32>
    "emitc.call"(%2) <{callee = @zero}> : (!emitc.ptr<i32>) -> ()
    %3 = "emitc.load"(%1) : (!emitc.lvalue<i32>) -> i32
    %4 = "emitc.constant"() <{value = -1 : i32}> : () -> i32
    "emitc.assign"(%1, %4) : (!emitc.lvalue<i32>, i32) -> ()
    "emitc.return"(%3) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (!emitc.ptr<i32>) -> (), specifiers = ["extern"], sym_name = "zero"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mul_accept_1 {
            input: r#"func.func @add_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.add" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32) {
  %1 = "emitc.add" (%arg0, %arg1) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
  return
}

func.func @div_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.div" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @mul_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.mul" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @rem(%arg0: i32, %arg1: i32) {
  %1 = "emitc.rem" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_int(%arg0: i32, %arg1: i32) {
  %1 = "emitc.sub" (%arg0, %arg1) : (i32, i32) -> i32
  return
}

func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: !emitc.ptr<f32>) {
  %1 = "emitc.sub" (%arg0, %arg1) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
  return
}
"#,
            custom: r#"module {
  func.func @add_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @add_pointer(%arg0: !emitc.ptr<f32>, %arg1: i32) {
    %0 = emitc.add %arg0, %arg1 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    return
  }
  func.func @div_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.div %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @mul_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.mul %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @rem(%arg0: i32, %arg1: i32) {
    %0 = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_int(%arg0: i32, %arg1: i32) {
    %0 = emitc.sub %arg0, %arg1 : (i32, i32) -> i32
    return
  }
  func.func @sub_pointer(%arg0: !emitc.ptr<f32>, %arg1: !emitc.ptr<f32>) {
    %0 = emitc.sub %arg0, %arg1 : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "add_int"}> ({
  ^bb0(%arg12: i32, %arg13: i32):
    %6 = "emitc.add"(%arg12, %arg13) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, i32) -> (), sym_name = "add_pointer"}> ({
  ^bb0(%arg10: !emitc.ptr<f32>, %arg11: i32):
    %5 = "emitc.add"(%arg10, %arg11) : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "div_int"}> ({
  ^bb0(%arg8: i32, %arg9: i32):
    %4 = "emitc.div"(%arg8, %arg9) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "mul_int"}> ({
  ^bb0(%arg6: i32, %arg7: i32):
    %3 = "emitc.mul"(%arg6, %arg7) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "rem"}> ({
  ^bb0(%arg4: i32, %arg5: i32):
    %2 = "emitc.rem"(%arg4, %arg5) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "sub_int"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %1 = "emitc.sub"(%arg2, %arg3) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.ptr<f32>, !emitc.ptr<f32>) -> (), sym_name = "sub_pointer"}> ({
  ^bb0(%arg0: !emitc.ptr<f32>, %arg1: !emitc.ptr<f32>):
    %0 = "emitc.sub"(%arg0, %arg1) : (!emitc.ptr<f32>, !emitc.ptr<f32>) -> !emitc.opaque<"ptrdiff_t">
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
