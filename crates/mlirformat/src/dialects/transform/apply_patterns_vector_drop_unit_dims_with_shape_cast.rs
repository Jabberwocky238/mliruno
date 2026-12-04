#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply vector patterns to fold unit dims with vector.shape_cast Ops:
///   - DropUnitDimFromElementwiseOps
///   - DropUnitDimsFromScfForOp
///   - DropUnitDimsFromTransposeOp
///
/// Excludes patterns for vector.transfer Ops. This is complemented by
/// shape_cast folding patterns.
#[mlir::op("transform.apply_patterns.vector.drop_unit_dims_with_shape_cast", format = "attr-dict")]
pub struct ApplyDropUnitDimWithShapeCastPatternsOp<'a> {
}
