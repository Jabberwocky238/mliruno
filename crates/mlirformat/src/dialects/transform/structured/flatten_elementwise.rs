use super::*;

#[mlir::op(
    "transform.structured.flatten_elementwise",
    format = "$target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed))
)]
pub struct FlattenElementwiseLinalgOp {
    pub target: ValueId,
    pub transformed: Ty,
}
