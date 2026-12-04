#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.constant`: Constant operation
///
/// The `emitc.constant` operation produces an SSA value equal to some constant
/// specified by an attribute. This can be used to form simple integer and
/// floating point constants, as well as more exotic things like tensor
/// constants. The `emitc.constant` operation also supports the EmitC opaque
/// attribute and the EmitC opaque type. Since folding is supported,
/// it should not be used with pointers.
///
/// Example:
///
/// ```mlir
/// // Integer constant
/// %0 = "emitc.constant"(){value = 42 : i32} : () -> i32
///
/// // Constant emitted as `char = CHAR_MIN;`
/// %1 = "emitc.constant"() {value = #emitc.opaque<"CHAR_MIN">}
///   : () -> !emitc.opaque<"char">
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op(
    "emitc.constant",
    results(result),
    traits(ConstantLike)
)]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_accept_0 {
            input: r#"func.func @no_crash_emitc_switch_unsigned_condition() {
  %0 = "emitc.constant"() {value = 1 : ui32} : () -> ui32
  emitc.switch %0 : ui32
  case 2 {
    emitc.yield
  }
  default {
    emitc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_crash_emitc_switch_unsigned_condition() {
    %0 = "emitc.constant"() <{value = 1 : ui32}> : () -> ui32
    emitc.switch %0 : ui32 
    case 2 {
      yield
    }
    default {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_emitc_switch_unsigned_condition"}> ({
    %0 = "emitc.constant"() <{value = 1 : ui32}> : () -> ui32
    "emitc.switch"(%0) <{cases = array<i64: 2>}> ({
      "emitc.yield"() : () -> ()
    }, {
      "emitc.yield"() : () -> ()
    }) : (ui32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_1 {
            input: r#"emitc.declare_func @bar
emitc.func @bar(%arg0: i32) -> i32 {
    emitc.return %arg0 : i32
}


emitc.declare_func @foo
emitc.func @foo(%arg0: i32) -> i32 attributes {specifiers = ["static","inline"]} {
    emitc.return %arg0 : i32
}


emitc.declare_func @array_arg
emitc.func @array_arg(%arg0: !emitc.array<3xi32>) {
    emitc.return
}

emitc.declare_func @foo1
emitc.declare_func @foo2
emitc.func @foo1(%arg0: i32) -> i32 {
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    emitc.return %arg0 : i32
}
emitc.func @foo2(%arg0: i32) -> i32 {
    emitc.return %arg0 : i32
}
"#,
            custom: r#"module {
  emitc.declare_func @bar
  emitc.func @bar(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
  emitc.declare_func @foo
  emitc.func @foo(%arg0: i32) -> i32 attributes {specifiers = ["static", "inline"]} {
    return %arg0 : i32
  }
  emitc.declare_func @array_arg
  emitc.func @array_arg(%arg0: !emitc.array<3xi32>) {
    return
  }
  emitc.declare_func @foo1
  emitc.declare_func @foo2
  emitc.func @foo1(%arg0: i32) -> i32 {
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    return %arg0 : i32
  }
  emitc.func @foo2(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.declare_func"() <{sym_name = @bar}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "bar"}> ({
  ^bb0(%arg4: i32):
    "emitc.return"(%arg4) : (i32) -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @foo}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, specifiers = ["static", "inline"], sym_name = "foo"}> ({
  ^bb0(%arg3: i32):
    "emitc.return"(%arg3) : (i32) -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @array_arg}> : () -> ()
  "emitc.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "array_arg"}> ({
  ^bb0(%arg2: !emitc.array<3xi32>):
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @foo1}> : () -> ()
  "emitc.declare_func"() <{sym_name = @foo2}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "foo1"}> ({
  ^bb0(%arg1: i32):
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    "emitc.return"(%arg1) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "foo2"}> ({
  ^bb0(%arg0: i32):
    "emitc.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_2 {
            input: r#"func.func @std_call() {
  %0 = call @one_result () : () -> i32
  %1 = call @one_result () : () -> i32
  return
}



func.func @std_call_two_results() {
  %0:2 = call @two_results () : () -> (i32, f32)
  %1:2 = call @two_results () : () -> (i32, f32)
  return
}



func.func @one_result() -> i32 {
  %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
  return %0 : i32
}



func.func @two_results() -> (i32, f32) {
  %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
  %1 = "emitc.constant"() <{value = 1.0 : f32}> : () -> f32
  return %0, %1 : i32, f32
}



func.func @single_return_statement(%arg0 : i32) -> i32 {
  return %arg0 : i32
}
"#,
            custom: r#"module {
  func.func @std_call() {
    %0 = call @one_result() : () -> i32
    %1 = call @one_result() : () -> i32
    return
  }
  func.func @std_call_two_results() {
    %0:2 = call @two_results() : () -> (i32, f32)
    %1:2 = call @two_results() : () -> (i32, f32)
    return
  }
  func.func @one_result() -> i32 {
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    return %0 : i32
  }
  func.func @two_results() -> (i32, f32) {
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "emitc.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    return %0, %1 : i32, f32
  }
  func.func @single_return_statement(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "std_call"}> ({
    %5 = "func.call"() <{callee = @one_result}> : () -> i32
    %6 = "func.call"() <{callee = @one_result}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "std_call_two_results"}> ({
    %3:2 = "func.call"() <{callee = @two_results}> : () -> (i32, f32)
    %4:2 = "func.call"() <{callee = @two_results}> : () -> (i32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "one_result"}> ({
    %2 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, f32), sym_name = "two_results"}> ({
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "emitc.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    "func.return"(%0, %1) : (i32, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "single_return_statement"}> ({
  ^bb0(%arg0: i32):
    "func.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
