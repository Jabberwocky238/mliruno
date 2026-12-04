#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Patterns to sink extract slice across other operations.
#[mlir::op("transform.apply_patterns.linalg.extract_slice_sinking", format = "attr-dict")]
pub struct ApplyExtractSliceSinkingPatternsOp<'a> {
}
