#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that producers of tensor.extract_slice should swap and operate on
/// the result of the slice.
#[mlir::op("transform.apply_patterns.tensor.bubble_up_extract_slice", format = "attr-dict")]
pub struct ApplyBubbleUpExtractSlicePatternsOp<'a> {
}
