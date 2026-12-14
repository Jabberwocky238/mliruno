use super::*;

#[mlir::op(
    "transform.loop.parallel_for_to_nested_fors",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct ParallelForToNestedForOps {
    pub target: ValueId,
    pub transformed: Vec<Type<'static>>,
}
