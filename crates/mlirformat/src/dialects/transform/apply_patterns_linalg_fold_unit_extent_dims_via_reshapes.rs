#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns to fold unit-extent dimensions in operands/results of
/// linalg ops on tensors via reassociative reshape ops.
#[mlir::op("transform.apply_patterns.linalg.fold_unit_extent_dims_via_reshapes", format = "attr-dict")]
pub struct ApplyFoldUnitExtentDimsViaReshapesPatternsOp<'a> {
}
