use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.fold_unit_extent_dims_via_slices",
    format = "attr-dict"
)]
pub struct ApplyFoldUnitExtentDimsViaSlicesPatternsOp {

}
