use super::*;

#[mlir::op(
    "tosa.equal",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, SameOperandsElementType, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct EqualOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
