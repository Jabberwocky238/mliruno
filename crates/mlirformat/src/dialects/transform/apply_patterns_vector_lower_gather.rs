#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.gather operations should be lowered to
/// finer-grained vector primitives.
#[mlir::op("transform.apply_patterns.vector.lower_gather", format = "attr-dict")]
pub struct ApplyLowerGatherPatternsOp<'a> {
}
