use super::*;

#[mlir::op(
    "transform.loop.coalesce",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopCoalesceOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
