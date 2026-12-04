#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to sink vector producer operations forward in a block to
/// place them immediately before their first use.
#[mlir::op("transform.apply_patterns.x86.sink_vector_producer_ops", format = "attr-dict")]
pub struct ApplySinkVectorProducerOpsPatternsOp<'a> {
}
