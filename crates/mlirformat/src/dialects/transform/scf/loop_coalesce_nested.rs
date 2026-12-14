use super::*;

#[mlir::op(
    "transform.loop.coalesce_nested",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct LoopCoalesceNestedOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
