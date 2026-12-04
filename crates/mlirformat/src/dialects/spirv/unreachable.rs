#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Unreachable`: Behavior is undefined if this instruction is executed.
///
/// This instruction must be the last instruction in a block.
#[mlir::op(
    "spirv.Unreachable",
    format = "attr-dict",
    traits(IsTerminator),
    verifier
)]
pub struct UnreachableOp<'a> {
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for UnreachableOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ir = v.ssa();
            let Some(p) = v.parents().first().copied() else { return Ok(()) };
            // in the entry block of a region of its parent
            let entry = ir.parent_block(op).is_some_and(|b| ir.regions(p).iter().any(|r| ir.blocks(*r).first() == Some(&b)));
            if entry {
                return Err("cannot be used in reachable block".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept unreachable_accept_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @unreachable() -> () "None" {
    spirv.Branch ^label
  ^label:
    spirv.Unreachable
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @unreachable() "None" {
      spirv.Branch ^bb1
    ^bb1:  // pred: ^bb0
      spirv.Unreachable
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "unreachable"}> ({
      "spirv.Branch"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      "spirv.Unreachable"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unreachable_accept_1 {
            input: r#"func.func @unreachable_no_pred() {
    spirv.Return

  ^next:
    spirv.Unreachable
}

func.func @unreachable_with_pred() {
    spirv.Return

  ^parent:
    spirv.Branch ^unreachable

  ^unreachable:
    spirv.Unreachable
}
"#,
            custom: r#"module {
  func.func @unreachable_no_pred() {
    spirv.Return
  ^bb1:  // no predecessors
    spirv.Unreachable
  }
  func.func @unreachable_with_pred() {
    spirv.Return
  ^bb1:  // no predecessors
    spirv.Branch ^bb2
  ^bb2:  // pred: ^bb1
    spirv.Unreachable
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unreachable_no_pred"}> ({
    "spirv.Return"() : () -> ()
  ^bb1:  // no predecessors
    "spirv.Unreachable"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "unreachable_with_pred"}> ({
    "spirv.Return"() : () -> ()
  ^bb1:  // no predecessors
    "spirv.Branch"()[^bb2] : () -> ()
  ^bb2:  // pred: ^bb1
    "spirv.Unreachable"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept unreachable_accept_2 {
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
        reject_verify unreachable_reject_verify_3 {
            input: r#"func.func @unreachable() {
  spirv.Unreachable
}
"#,
            error: r#"'spirv.Unreachable' op cannot be used in reachable block"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for UnreachableOp<'a> {}
