use super::*;

/// Division of sizes and indices
#[mlir::op(
    "shape.div",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SizeOrIndex(result), AnyTypeOf<Shape_SizeOrIndexType>(lhs, rhs, result))
)]
pub struct DivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
