use super::*;

#[mlir::op(
    "tosa.tile",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct TileOp {
    pub input1: ValueId,
    pub multiples: ValueId,
    pub output: Type<'static>,
}
