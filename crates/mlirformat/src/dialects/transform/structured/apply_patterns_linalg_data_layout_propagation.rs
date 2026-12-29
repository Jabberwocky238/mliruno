use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns.linalg.data_layout_propagation",
    format = "attr-dict",
    traits(BoolAttr(poison_padding))
)]
pub struct ApplyDataLayoutPropagationPatternsOp {
    #[attr(default = "false")]
    pub poison_padding: Option<Attr>,
}
