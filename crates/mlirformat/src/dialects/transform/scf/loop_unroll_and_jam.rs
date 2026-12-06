use super::*;

#[mlir::op(
    "transform.loop.unroll_and_jam",
    format = "$target attr-dict `:` type($target)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopUnrollAndJamOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub factor: Attribute<'static>,
    pub target_ty: Type<'static>,
}
