#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that redundant tensor.insert_slice rank reductions should be
/// dropped. E.g., cases where a tensor.extract_slice rank reduction immediately
/// follows an inverse tensor.insert_slice rank expansion.
#[mlir::op("transform.apply_patterns.tensor.drop_redundant_insert_slice_rank_expansion", format = "attr-dict")]
pub struct ApplyDropRedundantInsertSliceRankExpansionPatternsOp<'a> {
}
