use super::*;

#[mlir::op(
    "tosa.greater_equal",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, SameOperandsElementType, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct GreaterEqualOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
