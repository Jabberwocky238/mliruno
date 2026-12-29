use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns.tensor.fold_tensor_empty",
    format = "attr-dict",
    traits(BoolAttr(fold_single_use_only))
)]
pub struct ApplyFoldTensorEmptyPatternsOp {
    #[attr(default = "false")]
    pub fold_single_use_only: Option<Attr>,
}
