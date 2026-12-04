#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector create_mask-like operations should be lowered to
/// finer-grained vector primitives.
#[mlir::op("transform.apply_patterns.vector.lower_create_mask", format = "attr-dict")]
pub struct ApplyLowerCreateMaskPatternsOp<'a> {
}
