#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that 1D vector interleave and deinterleave operations should be
/// rewritten as vector shuffle operations.
///
/// This is motivated by some current codegen backends not handling vector
/// interleave and deinterleave operations.
#[mlir::op("transform.apply_patterns.vector.interleave_and_deinterleave_to_shuffle", format = "attr-dict")]
pub struct ApplyInterleaveAndDeinterleaveToShufflePatternsOp<'a> {
}
