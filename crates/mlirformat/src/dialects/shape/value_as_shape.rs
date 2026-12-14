use super::*;

/// Returns value as a shape
#[mlir::op(
    "shape.value_as_shape",
    format = "$arg attr-dict `:` type($arg) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<ValueAsShapeArg>(arg), AnyTypeOf<Shape_ShapeOrExtentTensorType>(result))
)]
pub struct ValueAsShapeOp {
    pub arg: ValueId,
    pub result: Type<'static>,
}
