#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to shuffle FMAs with x86 operations as operands
/// such that FMAs are grouped with respect to odd/even packed index.
#[mlir::op("transform.apply_patterns.x86.shuffle_vector_fma_ops", format = "attr-dict")]
pub struct ApplyShuffleVectorFMAOpsPatternsOp<'a> {
}
