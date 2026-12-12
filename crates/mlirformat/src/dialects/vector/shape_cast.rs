use super::*;

#[mlir::op(
    "vector.shape_cast",
    format = "$source attr-dict `:` type($source) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ShapeCast(source, result))
)]
pub struct ShapeCastOp {
    pub source: ValueId,
    pub result: Type<'static>,
}
