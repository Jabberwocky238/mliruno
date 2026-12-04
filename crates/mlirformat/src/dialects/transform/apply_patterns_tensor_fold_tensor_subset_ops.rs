#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.empty should be folded with tensor.extract_slice,
/// tensor.expand_shape and tensor.collapse_shape.
#[mlir::op("transform.apply_patterns.tensor.fold_tensor_subset_ops", format = "attr-dict")]
pub struct ApplyFoldTensorSubsetOpsPatternsOp<'a> {
}
