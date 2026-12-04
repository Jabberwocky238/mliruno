#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect a set of leading one dimension removal patterns.
///
/// These patterns insert vector.shape_cast to remove leading one dimensions
/// to expose more canonical forms of read/write/insert/extract operations.
/// With them, there are more chances that we can cancel out extract-insert
/// pairs or forward write-read pairs.
#[mlir::op("transform.apply_patterns.vector.cast_away_vector_leading_one_dim", format = "attr-dict")]
pub struct ApplyCastAwayVectorLeadingOneDimPatternsOp<'a> {
}
