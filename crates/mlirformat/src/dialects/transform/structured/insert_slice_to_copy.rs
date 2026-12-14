use super::*;

#[mlir::op(
    "transform.structured.insert_slice_to_copy",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct InsertSliceToCopyOp {
    pub target: ValueId,
    pub transformed: Type<'static>,
}
