use super::*;

#[mlir::op(
    "transform.bufferization.empty_tensor_to_alloc_tensor",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct EmptyTensorToAllocTensorOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
