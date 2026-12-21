use super::*;

#[mlir::op(
    "transform.structured.insert_slice_to_copy",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct InsertSliceToCopyOp {
    pub target: ValueId,
    pub transformed: Ty,
}
