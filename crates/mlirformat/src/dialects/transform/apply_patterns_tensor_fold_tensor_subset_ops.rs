#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.empty should be folded with tensor.extract_slice,
/// tensor.expand_shape and tensor.collapse_shape.
#[mlir::op(
    "transform.apply_patterns.tensor.fold_tensor_subset_ops",
    format = "attr-dict"
)]
pub struct ApplyFoldTensorSubsetOpsPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_fold_tensor_subset_ops_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.fold_tensor_subset_ops"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.fold_tensor_subset_ops
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.fold_tensor_subset_ops"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
