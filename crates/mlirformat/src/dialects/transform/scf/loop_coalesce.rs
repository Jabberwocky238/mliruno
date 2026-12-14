use super::*;

#[mlir::op(
    "transform.loop.coalesce",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct LoopCoalesceOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
