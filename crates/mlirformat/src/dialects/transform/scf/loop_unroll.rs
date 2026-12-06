use super::*;

#[mlir::op(
    "transform.loop.unroll",
    format = "$target attr-dict `:` type($target)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopUnrollOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
    pub target_ty: Type<'static>,
}
