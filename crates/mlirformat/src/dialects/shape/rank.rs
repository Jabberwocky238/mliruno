use super::*;

/// Gets the rank of a shape
#[mlir::op(
    "shape.rank",
    format = "$shape attr-dict `:` type($shape) `->` type($rank)",
    traits(Pure, AnyTypeOf<Shape_ShapeOrExtentTensorType>(shape), AnyTypeOf<Shape_SizeOrIndexType>(rank)),
    verify(SizeOrIndex(rank))
)]
pub struct RankOp {
    pub shape: ValueId,
    pub rank: Ty,
}
