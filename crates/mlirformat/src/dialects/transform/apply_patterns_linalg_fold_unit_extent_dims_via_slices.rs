#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns to fold unit-extent dimensions in operands/results of
/// linalg ops on tensors via rank-reducing slices.
#[mlir::op(
    "transform.apply_patterns.linalg.fold_unit_extent_dims_via_slices",
    format = "attr-dict"
)]
pub struct ApplyFoldUnitExtentDimsViaSlicesPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_fold_unit_extent_dims_via_slices_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.linalg.fold_unit_extent_dims_via_slices"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.linalg.fold_unit_extent_dims_via_slices
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.linalg.fold_unit_extent_dims_via_slices"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
