#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect a set of patterns that fold elementwise op on vectors to the vector
/// dialect.
#[mlir::op("transform.apply_patterns.vector.elementwise_to_vector", format = "attr-dict")]
pub struct ApplyFoldElementwiseToVectorPatternsOp<'a> {
}
