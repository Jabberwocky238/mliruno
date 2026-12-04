#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.sub`: Subtraction operation
///
/// With the `emitc.sub` operation the arithmetic operator - (subtraction) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the substraction operation.
/// %0 = emitc.sub %arg0, %arg1 : (i32, i32) -> i32
/// %1 = emitc.sub %arg2, %arg3 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
/// %2 = emitc.sub %arg4, %arg5 : (!emitc.ptr<i32>, !emitc.ptr<i32>)
///     -> !emitc.ptrdiff_t
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// int32_t v7 = v1 - v2;
/// float* v8 = v3 - v4;
/// ptrdiff_t v9 = v5 - v6;
/// ```
#[mlir::op(
    "emitc.sub",
    format = "$lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)",
    results(result)
)]
pub struct SubOp<'a> {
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
        accept sub_accept_0 {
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
