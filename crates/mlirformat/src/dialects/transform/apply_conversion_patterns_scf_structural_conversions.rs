#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns for performing structural conversions of SCF operations.
#[mlir::op("transform.apply_conversion_patterns.scf.structural_conversions", format = "attr-dict")]
pub struct ApplySCFStructuralConversionPatternsOp<'a> {
}
