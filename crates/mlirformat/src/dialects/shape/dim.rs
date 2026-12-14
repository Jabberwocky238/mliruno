use super::*;

/// Gets the specified extent from the shape of a shaped input
#[mlir::op(
    "shape.dim",
    format = "$value `,` $index attr-dict `:` type($value) `,`type($index) `->` type($extent)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<AnyShaped>(value), AnyTypeOf<Shape_SizeOrIndexType>(index, extent))
)]
pub struct DimOp {
    pub value: ValueId,
    pub index: ValueId,
    pub extent: Type<'static>,
}
