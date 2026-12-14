use super::*;

/// Concatenates two shapes
#[mlir::op(
    "shape.concat",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<Shape_ShapeOrExtentTensorType>(lhs, rhs, result))
)]
pub struct ConcatOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
