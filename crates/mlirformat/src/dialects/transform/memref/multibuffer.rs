use super::*;

#[mlir::op(
    "transform.memref.multibuffer",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct MemRefMultiBufferOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
    #[attr]
    pub skip_analysis: bool,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
