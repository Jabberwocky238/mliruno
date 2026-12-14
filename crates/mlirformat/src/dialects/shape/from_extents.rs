use super::*;

/// Creates a shape from extents
#[mlir::op(
    "shape.from_extents",
    format = "$extents attr-dict `:` type($extents)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<Shape_SizeOrIndexType>(extents), AnyTypeOf<Shape_ShapeType>(shape))
)]
pub struct FromExtentsOp {
    pub extents: Vec<ValueId>,
    pub shape: Type<'static>,
}
