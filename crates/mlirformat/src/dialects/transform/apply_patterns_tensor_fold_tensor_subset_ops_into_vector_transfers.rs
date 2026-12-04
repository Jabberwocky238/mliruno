#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.extract_slice -> vector.transfer_read and
/// vector.transfer_write -> tensor.insert_slice op chains should be folded into
/// vector tranfer read and write ops
#[mlir::op("transform.apply_patterns.tensor.fold_tensor_subset_ops_into_vector_transfers", format = "attr-dict")]
pub struct ApplyFoldTensorSubsetOpsIntoVectorTransfersPatternsOp<'a> {
}
