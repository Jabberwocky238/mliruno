use super::*;

#[mlir::op(
    "transform.memref.multibuffer",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct MemRefMultiBufferOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
    #[attr]
    pub skip_analysis: bool,
    pub transformed: Type<'static>,
}
