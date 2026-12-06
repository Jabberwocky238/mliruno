use super::*;

#[mlir::op(
    "transform.apply_patterns.tensor.fold_tensor_empty",
    format = "attr-dict"
)]
pub struct ApplyFoldTensorEmptyPatternsOp {
    #[attr(default = "false")]
    pub fold_single_use_only: Option<Attribute<'static>>,
}
