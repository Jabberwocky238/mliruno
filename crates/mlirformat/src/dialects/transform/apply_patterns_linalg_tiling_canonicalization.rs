#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects canonicalization patterns relevant to apply after tiling patterns.
#[mlir::op("transform.apply_patterns.linalg.tiling_canonicalization", format = "attr-dict")]
pub struct ApplyTilingCanonicalizationPatternsOp<'a> {
}
