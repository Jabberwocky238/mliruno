use super::*;

/// Gets the specified extent from a shape or extent tensor
#[mlir::op(
    "shape.get_extent",
    format = "$shape `,` $dim attr-dict `:` type($shape) `,` type($dim) `->` type($extent)",
    traits(Pure, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shape), AnyTypeOf<Shape_SizeOrIndexType>(dim, extent)),
    verify(SizeOrIndex(extent))
)]
pub struct GetExtentOp {
    pub shape: ValueId,
    pub dim: ValueId,
    pub extent: Ty,
}
