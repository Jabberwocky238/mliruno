#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect a set of patterns that fold arithmetic extension on floating point
/// into vector contract for the backends with native support.
#[mlir::op("transform.apply_patterns.vector.fold_arith_extension", format = "attr-dict")]
pub struct ApplyFoldArithExtensionPatternsOp<'a> {
}
