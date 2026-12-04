#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Kill`: Deprecated (use OpTerminateInvocation or OpDemoteToHelperInvocation).
///
/// Fragment-shader discard.
///
/// Ceases all further processing in any invocation that executes it: Only
/// instructions these invocations executed before OpKill have observable
/// side effects. If this instruction is executed in non-uniform control
/// flow, all subsequent control flow is non-uniform (for invocations that
/// continue to execute).
///
/// This instruction must be the last instruction in a block.
///
/// This instruction is only valid in the Fragment Execution Model.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.Kill
/// ```
#[mlir::op(
    "spirv.Kill",
    format = "attr-dict",
    traits(IsTerminator)
)]
pub struct KillOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept kill_accept_0 {
            input: r#"func.func @kill() {
  spirv.Kill
}
"#,
            custom: r#"module {
  func.func @kill() {
    spirv.Kill
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "kill"}> ({
    "spirv.Kill"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kill_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @callee() -> () "None" {
    spirv.Kill
  }

  spirv.func @do_not_inline_kill() -> () "None" {
    spirv.FunctionCall @callee() : () -> ()
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @callee() "None" {
      spirv.Kill
    }
    spirv.func @do_not_inline_kill() "None" {
      spirv.FunctionCall @callee() : () -> ()
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
      "spirv.Kill"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "do_not_inline_kill"}> ({
      "spirv.FunctionCall"() <{callee = @callee}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kill_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @ret() -> () "None" {
    spirv.Return
  }

  spirv.func @ret_val() -> (i32) "None" {
    %0 = spirv.Variable : !spirv.ptr<i32, Function>
    %1 = spirv.Load "Function" %0 : i32
    spirv.ReturnValue %1 : i32
  }

  spirv.func @unreachable() "None" {
    spirv.Return
  ^bb1:
    spirv.Unreachable
  }

  spirv.func @kill() -> () "None" {
    spirv.Kill
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @ret() "None" {
      spirv.Return
    }
    spirv.func @ret_val() -> i32 "None" {
      %0 = spirv.Variable : !spirv.ptr<i32, Function>
      %1 = spirv.Load "Function" %0 : i32
      spirv.ReturnValue %1 : i32
    }
    spirv.func @unreachable() "None" {
      spirv.Return
    ^bb1:  // no predecessors
      spirv.Unreachable
    }
    spirv.func @kill() "None" {
      spirv.Kill
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "ret"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "ret_val"}> ({
      %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<i32, Function>
      %1 = "spirv.Load"(%0) : (!spirv.ptr<i32, Function>) -> i32
      "spirv.ReturnValue"(%1) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "unreachable"}> ({
      "spirv.Return"() : () -> ()
    ^bb1:  // no predecessors
      "spirv.Unreachable"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "kill"}> ({
      "spirv.Kill"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
