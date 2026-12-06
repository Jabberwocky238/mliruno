use super::*;

#[mlir::op(
    "tosa.greater",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, SameOperandsElementType, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct GreaterOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
