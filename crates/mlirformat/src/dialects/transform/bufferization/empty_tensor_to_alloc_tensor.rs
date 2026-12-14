use super::*;

#[mlir::op(
    "transform.bufferization.empty_tensor_to_alloc_tensor",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, AnyTypeOf<Transform_TensorEmptyOp>(target), AnyTypeOf<Transform_BufferizationAllocTensorOp>(transformed))
)]
pub struct EmptyTensorToAllocTensorOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
