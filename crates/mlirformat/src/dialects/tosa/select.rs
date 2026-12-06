use super::*;

#[mlir::op(
    "tosa.select",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct SelectOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub input3: ValueId,
    pub output: Type<'static>,
}
