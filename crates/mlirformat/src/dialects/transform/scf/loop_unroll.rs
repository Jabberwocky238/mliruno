use super::*;

#[mlir::op(
    "transform.loop.unroll",
    format = "$target attr-dict `:` type($target)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct LoopUnrollOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
}
