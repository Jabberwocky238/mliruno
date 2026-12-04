#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Patterns that remove redundant Vector Ops by re-ordering them with
/// e.g. elementwise Ops.
///
/// Example:
/// ```text
/// %at = vector.transpose %a, [1, 0]: vector<4x2xf32> to vector<2x4xf32>
/// %bt = vector.transpose %b, [1, 0]: vector<4x2xf32> to vector<2x4xf32>
/// %r = arith.addf %at, %bt : vector<2x4xf32>
/// ```
/// gets converted to:
/// ```text
/// %0 = arith.addf %a, %b : vector<4x2xf32>
/// %r = vector.transpose %0, [1, 0] : vector<2x4xf32>
/// ```
/// At the moment, these patterns are limited to vector.broadcast,
/// vector.transpose and vector.extract.
#[mlir::op("transform.apply_patterns.vector.sink_ops", format = "attr-dict")]
pub struct ApplySinkVectorPatternsOp<'a> {
}
