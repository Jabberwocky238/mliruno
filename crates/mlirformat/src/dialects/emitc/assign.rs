#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.assign`: Assign operation
///
/// The `emitc.assign` operation stores an SSA value to the location designated by an
/// EmitC variable. This operation doesn't return any value. The assigned value
/// must be of the same type as the variable being assigned. The operation is
/// emitted as a C/C++ '=' operator.
///
/// Example:
///
/// ```mlir
/// // Integer variable
/// %0 = "emitc.variable"(){value = 42 : i32} : () -> !emitc.lvalue<i32>
/// %1 = emitc.call_opaque "foo"() : () -> (i32)
///
/// // Assign emitted as `... = ...;`
/// "emitc.assign"(%0, %1) : (!emitc.lvalue<i32>, i32) -> ()
/// ```
#[mlir::op(
    "emitc.assign",
    format = "$value `:` type($value) `to` $var `:` type($var) attr-dict",
    effects(write(operand = 0))
)]
pub struct AssignOp<'a> {
    #[slot(var_ty)]
    pub var: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(strip = "emitc.lvalue")]
    pub var_ty: Type<'a>,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept assign_accept_0 {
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
        accept assign_accept_1 {
            input: r#"func.func @test_if(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
  }
  return
}



func.func @test_if_else(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
    %0 = emitc.call_opaque "func_true"(%arg1) : (f32) -> i32
  } else {
    %0 = emitc.call_opaque "func_false"(%arg1) : (f32) -> i32
  }
  return
}



func.func @test_if_yield(%arg0: i1, %arg1: f32) {
  %0 = "emitc.constant"() <{value = 0 : i8}> : () -> i8
  %x = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
  %y = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f64>
  emitc.if %arg0 {
    %1 = emitc.call_opaque "func_true_1"(%arg1) : (f32) -> i32
    %2 = emitc.call_opaque "func_true_2"(%arg1) : (f32) -> f64
    emitc.assign %1 : i32 to %x : !emitc.lvalue<i32>
    emitc.assign %2 : f64 to %y : !emitc.lvalue<f64>
  } else {
    %1 = emitc.call_opaque "func_false_1"(%arg1) : (f32) -> i32
    %2 = emitc.call_opaque "func_false_2"(%arg1) : (f32) -> f64
    emitc.assign %1 : i32 to %x : !emitc.lvalue<i32>
    emitc.assign %2 : f64 to %y : !emitc.lvalue<f64>
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_if(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_else(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_true"(%arg1)  : (f32) -> i32
    } else {
      %0 = call_opaque "func_false"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_yield(%arg0: i1, %arg1: f32) {
    %0 = "emitc.constant"() <{value = 0 : i8}> : () -> i8
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    %2 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f64>
    emitc.if %arg0 {
      %3 = call_opaque "func_true_1"(%arg1)  : (f32) -> i32
      %4 = call_opaque "func_true_2"(%arg1)  : (f32) -> f64
      assign %3 : i32 to %1 : <i32>
      assign %4 : f64 to %2 : <f64>
    } else {
      %3 = call_opaque "func_false_1"(%arg1)  : (f32) -> i32
      %4 = call_opaque "func_false_2"(%arg1)  : (f32) -> f64
      assign %3 : i32 to %1 : <i32>
      assign %4 : f64 to %2 : <f64>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg4: i1, %arg5: f32):
    "emitc.if"(%arg4) ({
      %9 = "emitc.call_opaque"(%arg5) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg2: i1, %arg3: f32):
    "emitc.if"(%arg2) ({
      %8 = "emitc.call_opaque"(%arg3) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %7 = "emitc.call_opaque"(%arg3) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_yield"}> ({
  ^bb0(%arg0: i1, %arg1: f32):
    %0 = "emitc.constant"() <{value = 0 : i8}> : () -> i8
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    %2 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f64>
    "emitc.if"(%arg0) ({
      %5 = "emitc.call_opaque"(%arg1) <{callee = "func_true_1"}> : (f32) -> i32
      %6 = "emitc.call_opaque"(%arg1) <{callee = "func_true_2"}> : (f32) -> f64
      "emitc.assign"(%1, %5) : (!emitc.lvalue<i32>, i32) -> ()
      "emitc.assign"(%2, %6) : (!emitc.lvalue<f64>, f64) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %3 = "emitc.call_opaque"(%arg1) <{callee = "func_false_1"}> : (f32) -> i32
      %4 = "emitc.call_opaque"(%arg1) <{callee = "func_false_2"}> : (f32) -> f64
      "emitc.assign"(%1, %3) : (!emitc.lvalue<i32>, i32) -> ()
      "emitc.assign"(%2, %4) : (!emitc.lvalue<f64>, f64) -> ()
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
