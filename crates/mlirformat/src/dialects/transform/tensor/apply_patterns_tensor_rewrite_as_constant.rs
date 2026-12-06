use super::*;

#[mlir::op(
    "transform.apply_patterns.tensor.rewrite_as_constant",
    format = "(`aggressive` $aggressive^)? attr-dict"
)]
pub struct ApplyRewriteTensorOpsAsConstantPatternsOp {
    #[attr]
    pub aggressive: bool,
}
