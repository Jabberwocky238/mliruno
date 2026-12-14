use super::*;

/// Creates a dimension tensor from a shape
#[mlir::op(
    "shape.to_extent_tensor",
    format = "$input attr-dict `:` type($input) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<Shape_ShapeOrExtentTensorType>(input), AnyTypeOf<IndexTensor>(result))
)]
pub struct ToExtentTensorOp {
    pub input: ValueId,
    pub result: Type<'static>,
}
