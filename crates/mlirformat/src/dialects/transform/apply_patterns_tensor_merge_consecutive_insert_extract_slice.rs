#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that consecutive tensor.extract_slice/tensor.insert_slice ops
/// should be merged into a single op. These patterns are not canonicalizations
/// because the bufferization is sensitive to IR structure.
#[mlir::op(
    "transform.apply_patterns.tensor.merge_consecutive_insert_extract_slice",
    format = "attr-dict"
)]
pub struct ApplyMergeConsecutiveInsertExtractSlicePatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_merge_consecutive_insert_extract_slice_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.merge_consecutive_insert_extract_slice"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.merge_consecutive_insert_extract_slice
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.merge_consecutive_insert_extract_slice"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
