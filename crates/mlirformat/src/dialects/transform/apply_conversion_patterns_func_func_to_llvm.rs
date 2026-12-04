#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert Func dialect ops to LLVM dialect ops.
/// These patterns require an "LLVMTypeConverter".
#[mlir::op(
    "transform.apply_conversion_patterns.func.func_to_llvm",
    format = "attr-dict"
)]
pub struct ApplyFuncToLLVMConversionPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_conversion_patterns_func_func_to_llvm_written {
            input: r#"func.func @f() {
  "transform.apply_conversion_patterns.func.func_to_llvm"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_conversion_patterns.func.func_to_llvm
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_conversion_patterns.func.func_to_llvm"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
