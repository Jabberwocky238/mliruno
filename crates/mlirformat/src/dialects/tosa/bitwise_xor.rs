use super::*;

#[mlir::op(
    "tosa.bitwise_xor",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct BitwiseXorOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
