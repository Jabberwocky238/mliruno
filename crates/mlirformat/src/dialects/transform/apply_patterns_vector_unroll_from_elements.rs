#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector from_elements operations should be unrolled
/// along the outermost dimension.
#[mlir::op("transform.apply_patterns.vector.unroll_from_elements", format = "attr-dict")]
pub struct ApplyUnrollFromElementsPatternsOp<'a> {
}
