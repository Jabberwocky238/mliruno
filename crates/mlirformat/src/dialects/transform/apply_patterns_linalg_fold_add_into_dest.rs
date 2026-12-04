#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns to replace linalg.add when destination passing suffices
/// for achieving the sum.
#[mlir::op("transform.apply_patterns.linalg.fold_add_into_dest", format = "attr-dict")]
pub struct ApplyFoldAddIntoDestPatternsOp<'a> {
}
