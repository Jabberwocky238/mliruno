use super::*;

/// Returns shape of a value or shaped type operand
#[mlir::op(
    "shape.shape_of",
    format = "$arg attr-dict `:` type($arg) `->` type($result)",
    traits(Pure, ShapeOrExtentTensor(result), AnyTypeOf<ShapedOrValueShape>(arg), AnyTypeOf<Shape_ShapeOrExtentTensorType>(result))
)]
pub struct ShapeOfOp {
    pub arg: ValueId,
    pub result: Ty,
}
