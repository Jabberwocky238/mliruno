use super::*;

#[mlir::op(
    "tosa.pow",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct PowOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
