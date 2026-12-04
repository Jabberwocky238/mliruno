#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.extract_slice -> vector.transfer_read and
/// vector.transfer_write -> tensor.insert_slice op chains should be folded into
/// vector tranfer read and write ops
#[mlir::op(
    "transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers",
    format = "attr-dict"
)]
pub struct ApplyFoldTensorSubsetOpsIntoVectorTransfersPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_fold_tensor_subset_ops_into_vector_transfers_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
