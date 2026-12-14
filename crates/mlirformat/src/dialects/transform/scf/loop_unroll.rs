use super::*;

#[mlir::op(
    "transform.loop.unroll",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), ConfinedAttr<I64Attr, IntPositive>(factor))
)]
pub struct LoopUnrollOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
}
