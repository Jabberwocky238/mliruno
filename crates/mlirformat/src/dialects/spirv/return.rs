#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;

/// `spirv.Return`: Return with no value from a function with void return type.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.Return
/// ```
#[mlir::op(
    "spirv.Return",
    format = "attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects(),
    verifier
)]
pub struct ReturnOp<'a> {
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ReturnOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let Some(ft) = v.parents().iter().find(|p| v.ssa().name(**p) == "spirv.func").and_then(|f| Rules::function_type(v.ssa(), *f)) else { return Ok(()) };
            if v.ssa().name(op) == "spirv.Return" {
                if !ft.results.is_empty() {
                    return Err("cannot be used in functions returning value".into());
                }
            } else if ft.results.len() != 1 {
                return Err(alloc::format!("returns 1 value but enclosing function requires {} results", ft.results.len()));
            } else if let Some(t) = __inputs.first().filter(|_| __inputs.len() == v.ssa().operands(op).len())
                && !Rules::same(t, &ft.results[0])
            {
                return Err(alloc::format!(" return value's type ({t}) mismatch with function's result type ({})", ft.results[0]));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept return_accept_0 {
            input: r#"func.func @branch() -> () {
  spirv.Branch ^next
^next:
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @branch() {
    spirv.Branch ^bb1
  ^bb1:  // pred: ^bb0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch"}> ({
    "spirv.Branch"()[^bb1] : () -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_1 {
            input: r#"func.func @assume_true(%arg : i1) -> () {
  spirv.KHR.AssumeTrue %arg
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @assume_true(%arg0: i1) {
    spirv.KHR.AssumeTrue %arg0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "assume_true"}> ({
  ^bb0(%arg0: i1):
    "spirv.KHR.AssumeTrue"(%arg0) : (i1) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_2 {
            input: r#"func.func @undef() -> () {
  %0 = spirv.Undef : f32
  %1 = spirv.Undef : vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @undef() {
    %0 = spirv.Undef : f32
    %1 = spirv.Undef : vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "undef"}> ({
    %0 = "spirv.Undef"() : () -> f32
    %1 = "spirv.Undef"() : () -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify return_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @work() -> (i32) "None" {
    spirv.Return
  }
}
"#,
            error: r#"'spirv.Return' op cannot be used in functions returning value"#,
        }
        reject_verify return_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @in_nested_region(%cond: i1) -> (i32) "None" {
    spirv.mlir.selection {
      spirv.BranchConditional %cond, ^then, ^merge
    ^then:
      spirv.Return
    ^merge:
      spirv.mlir.merge
    }

    %zero = spirv.Constant 0: i32
    spirv.ReturnValue %zero: i32
  }
}
"#,
            error: r#"'spirv.Return' op cannot be used in functions returning value"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ReturnOp<'a> {}
