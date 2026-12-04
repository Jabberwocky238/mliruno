#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor.concat ops should be decomposed into a chain of
/// tensor.insert_slice operations inserting into a materialized destination.
#[mlir::op("transform.apply_patterns.tensor.decompose_concat", format = "attr-dict")]
pub struct ApplyDecomposeTensorConcatPatternsOp<'a> {
}
