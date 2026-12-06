use super::*;

#[mlir::op(
    "transform.loop.coalesce",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopCoalesceOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
