#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that promote inputs to outputs and remove unused inputs of
/// `linalg.generic` ops.
#[mlir::op("transform.apply_patterns.linalg.erase_unnecessary_inputs", format = "attr-dict")]
pub struct ApplyEraseUnnecessaryInputsPatternsOp<'a> {
}
