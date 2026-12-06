use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.erase_unnecessary_inputs",
    format = "attr-dict"
)]
pub struct ApplyEraseUnnecessaryInputsPatternsOp {

}
