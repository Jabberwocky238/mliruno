#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply patterns that vectorize tensor.pad.
///
/// These patterns rewrite tensor.pad Ops using vector.transfer_read and
/// vector.transfer_write operations. This is done either by:
///   1. Folding tensor.pad with an existing vector.transfer_read /
///   vector.transfer_write Op (generated prior to running these patterns).
///   2. Rewriting it (when matched together with q tensor.insert_slice
///   consumer Op) as a vector.transfer_read + vector.transfer_write pair.
///
/// In both cases, these patterns look at producers and consumers for the
/// matched tensor.pad Op to find opportunities for vectorization.
#[mlir::op("transform.apply_patterns.linalg.pad_vectorization", format = "attr-dict")]
pub struct ApplyPadVectorizationPatternsOp<'a> {
}
