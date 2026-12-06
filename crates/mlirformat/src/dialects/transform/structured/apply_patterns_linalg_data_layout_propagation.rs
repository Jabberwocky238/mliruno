use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.data_layout_propagation",
    format = "attr-dict"
)]
pub struct ApplyDataLayoutPropagationPatternsOp {
    #[attr(default = "false")]
    pub poison_padding: Option<Attribute<'static>>,
}
