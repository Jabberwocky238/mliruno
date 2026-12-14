use super::*;

#[mlir::op(
    "transform.loop.forall_to_for",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct ForallToForOp {
    pub target: ValueId,
    pub transformed: Vec<Type<'static>>,
}
