#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Patterns that replace redundant Vector Ops (followed by
/// `vector.load`/`vector.store`) with either vector.load/vector.store or
/// `memref.load`/`memref.store`. Currently limited to 1-element vectors.
///
/// Example:
/// ```text
/// vector.load %arg0[%arg1] : memref<?xf32>, vector<4xf32>
/// vector.extract %0[1] : f32 from vector<4xf32>
/// ```
/// Gets converted to:
/// ```text
/// %c1 = arith.constant 1 : index
/// %0 = arith.addi %arg1, %c1 overflow<nsw> : index
/// %1 = memref.load %arg0[%0] : memref<?xf32>
/// ```
#[mlir::op("transform.apply_patterns.vector.sink_mem_ops", format = "attr-dict")]
pub struct ApplySinkVectorMemPatternsOp<'a> {
}
