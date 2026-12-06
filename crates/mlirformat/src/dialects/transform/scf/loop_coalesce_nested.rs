use super::*;

#[mlir::op(
    "transform.loop.coalesce_nested",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopCoalesceNestedOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}
