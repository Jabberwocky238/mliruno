use super::*;

#[mlir::op(
    "tosa.reverse",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaResolvableShapeOperands)
)]
pub struct ReverseOp {
    pub input1: ValueId,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
