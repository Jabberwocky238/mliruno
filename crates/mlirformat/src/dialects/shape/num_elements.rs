use super::*;

/// Returns the number of elements for a given shape
#[mlir::op(
    "shape.num_elements",
    format = "$shape attr-dict `:` type($shape) `->` type($result)",
    traits(Pure, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shape), AnyTypeOf<Shape_SizeOrIndexType>(result)),
    verify(SizeOrIndex(result))
)]
pub struct NumElementsOp {
    pub shape: ValueId,
    pub result: Ty,
}
