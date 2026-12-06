use super::*;

#[mlir::op(
    "transform.apply_patterns.gpu.eliminate_barriers",
    format = "attr-dict"
)]
pub struct EliminateBarriersOp {

}
