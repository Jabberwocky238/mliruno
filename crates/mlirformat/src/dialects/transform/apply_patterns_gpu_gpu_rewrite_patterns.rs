#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects GPU rewrite patterns comprising:
/// 1. GpuAllReduceRewrite patterns
/// 2. GpuGlobalIdRewriter patterns
/// 3. GpuShuffleRewriter patterns
#[mlir::op(
    "transform.apply_patterns.gpu.gpu_rewrite_patterns",
    format = "attr-dict"
)]
pub struct ApplyGPURewritePatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_gpu_gpu_rewrite_patterns_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.gpu.gpu_rewrite_patterns"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.gpu.gpu_rewrite_patterns
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.gpu.gpu_rewrite_patterns"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
