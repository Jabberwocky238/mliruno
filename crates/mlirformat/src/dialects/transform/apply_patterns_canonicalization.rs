#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_patterns.canonicalization`: Populates canonicalization patterns
///
/// This op populates all canonicalization patterns of all loaded dialects in
/// an `apply_patterns` transform.
#[mlir::op("transform.apply_patterns.canonicalization", format = "attr-dict")]
pub struct ApplyCanonicalizationPatternsOp<'a> {
}
