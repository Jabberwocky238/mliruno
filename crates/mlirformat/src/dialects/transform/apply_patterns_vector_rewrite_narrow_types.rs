#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector narrow rewrite operations should be applied.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
///
/// Warning: these patterns currently only work for little endian targets.
#[mlir::op(
    "transform.apply_patterns.vector.rewrite_narrow_types",
    format = "attr-dict"
)]
pub struct ApplyRewriteNarrowTypePatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_rewrite_narrow_types_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.rewrite_narrow_types"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.rewrite_narrow_types
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.rewrite_narrow_types"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
