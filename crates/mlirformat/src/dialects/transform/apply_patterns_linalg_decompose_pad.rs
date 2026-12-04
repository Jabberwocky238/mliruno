#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to decompose tensor.pad into e.g. tensor::EmptyOp,
/// linalg::FillOp and tensor::InsertSliceOp.
#[mlir::op(
    "transform.apply_patterns.linalg.decompose_pad",
    format = "attr-dict"
)]
pub struct ApplyDecomposeTensorPadPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_decompose_pad_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.linalg.decompose_pad"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.linalg.decompose_pad
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.linalg.decompose_pad"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
