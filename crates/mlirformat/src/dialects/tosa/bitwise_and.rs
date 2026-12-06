use super::*;

#[mlir::op(
    "tosa.bitwise_and",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct BitwiseAndOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
