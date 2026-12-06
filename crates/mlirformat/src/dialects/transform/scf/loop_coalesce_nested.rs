use super::*;

#[mlir::op(
    "transform.loop.coalesce_nested",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopCoalesceNestedOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
