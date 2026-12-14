use super::*;

/// Returns the number of elements for a given shape
#[mlir::op(
    "shape.num_elements",
    format = "$shape attr-dict `:` type($shape) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SizeOrIndex(result), AnyTypeOf<Shape_ShapeOrExtentTensorType>(shape), AnyTypeOf<Shape_SizeOrIndexType>(result))
)]
pub struct NumElementsOp {
    pub shape: ValueId,
    pub result: Type<'static>,
}
