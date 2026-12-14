use super::*;

/// Gets the rank of a shape
#[mlir::op(
    "shape.rank",
    format = "$shape attr-dict `:` type($shape) `->` type($rank)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SizeOrIndex(rank), AnyTypeOf<Shape_ShapeOrExtentTensorType>(shape), AnyTypeOf<Shape_SizeOrIndexType>(rank))
)]
pub struct RankOp {
    pub shape: ValueId,
    pub rank: Type<'static>,
}
