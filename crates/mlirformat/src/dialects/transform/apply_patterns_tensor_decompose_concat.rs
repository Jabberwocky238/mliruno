#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.concat ops should be decomposed into a chain of
/// tensor.insert_slice operations inserting into a materialized destination.
#[mlir::op(
    "transform.apply_patterns.tensor.decompose_concat",
    format = "attr-dict"
)]
pub struct ApplyDecomposeTensorConcatPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_decompose_concat_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.decompose_concat"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.decompose_concat
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.decompose_concat"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
