#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that resolve `memref.dim` operations with values that are
/// defined by operations that implement the `ReifyRankedShapedTypeOpInterface`,
/// in terms of shapes of its input operands.
#[mlir::op(
    "transform.apply_patterns.memref.resolve_ranked_shaped_type_result_dims",
    format = "attr-dict"
)]
pub struct ApplyResolveRankedShapedTypeResultDimsPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_memref_resolve_ranked_shaped_type_result_dims_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.memref.resolve_ranked_shaped_type_result_dims"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.memref.resolve_ranked_shaped_type_result_dims
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.memref.resolve_ranked_shaped_type_result_dims"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
