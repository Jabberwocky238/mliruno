#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.asyncmark`: Mark the end of a group of asynchronous operations
///
/// This operation, in conjunction with `rocdl.wait.asyncmark`, forms the
/// compiler-provided framework for tracking explicitly asynchronous
/// memory operations, such as copies to LDS that use async intrinsics
/// and gfx1250's tensor loads.
///
/// Details of its behavior can be found in
/// [the LLVM documentation on async tracking](/llvm/docs/AMDGPUAsyncOperations.rst).
///
/// See `rocdl.wait.asyncmark`'s documentation for a usage example.
///
/// Example:
/// ```mlir
/// // Mark the end of an async operation group.
/// rocdl.asyncmark
/// ```
///
/// Available on gfx9 and later.
#[mlir::op(
    "rocdl.asyncmark",
    format = "attr-dict"
)]
pub struct AsyncmarkOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept asyncmark_written {
            input: r#"func.func @f() {
  "rocdl.asyncmark"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.asyncmark
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.asyncmark"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
