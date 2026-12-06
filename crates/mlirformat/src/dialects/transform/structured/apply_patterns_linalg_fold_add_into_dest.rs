use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.fold_add_into_dest",
    format = "attr-dict"
)]
pub struct ApplyFoldAddIntoDestPatternsOp {

}
