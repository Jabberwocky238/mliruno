use super::*;

#[mlir::op(
    "transform.loop.forall_to_parallel",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct ForallToParallelOp {
    pub target: ValueId,
    pub transformed: Vec<Type<'static>>,
}
