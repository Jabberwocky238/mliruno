use super::*;

/// Returns shape of a value or shaped type operand
#[mlir::op(
    "shape.shape_of",
    format = "$arg attr-dict `:` type($arg) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ShapeOrExtentTensor(result), AnyTypeOf<ShapedOrValueShape>(arg), AnyTypeOf<Shape_ShapeOrExtentTensorType>(result))
)]
pub struct ShapeOfOp {
    pub arg: ValueId,
    pub result: Type<'static>,
}
