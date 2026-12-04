#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns for expanding memref operations that modify the metadata
/// (sizes, offset, strides) of a memref into easier to analyze constructs.
#[mlir::op("transform.apply_patterns.memref.expand_strided_metadata", format = "attr-dict")]
pub struct ApplyExpandStridedMetadataPatternsOp<'a> {
}
