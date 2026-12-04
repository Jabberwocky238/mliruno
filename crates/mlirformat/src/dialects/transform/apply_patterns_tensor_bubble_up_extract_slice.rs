#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that producers of tensor.extract_slice should swap and operate on
/// the result of the slice.
#[mlir::op(
    "transform.apply_patterns.tensor.bubble_up_extract_slice",
    format = "attr-dict"
)]
pub struct ApplyBubbleUpExtractSlicePatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_bubble_up_extract_slice_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.bubble_up_extract_slice"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.bubble_up_extract_slice
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.bubble_up_extract_slice"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
