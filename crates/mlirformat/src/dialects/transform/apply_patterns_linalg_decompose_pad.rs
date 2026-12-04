#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to decompose tensor.pad into e.g. tensor::EmptyOp,
/// linalg::FillOp and tensor::InsertSliceOp.
#[mlir::op("transform.apply_patterns.linalg.decompose_pad", format = "attr-dict")]
pub struct ApplyDecomposeTensorPadPatternsOp<'a> {
}
