use super::*;

#[mlir::op(
    "transform.memref.multibuffer",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(transformed), ConfinedAttr<I64Attr, IntPositive>(factor))
)]
pub struct MemRefMultiBufferOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
    pub skip_analysis: bool,
    pub transformed: Type<'static>,
}
