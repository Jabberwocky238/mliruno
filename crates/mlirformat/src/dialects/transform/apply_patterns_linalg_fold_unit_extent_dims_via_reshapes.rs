#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns to fold unit-extent dimensions in operands/results of
/// linalg ops on tensors via reassociative reshape ops.
#[mlir::op(
    "transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes",
    format = "attr-dict"
)]
pub struct ApplyFoldUnitExtentDimsViaReshapesPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_fold_unit_extent_dims_via_reshapes_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
