use super::*;

#[mlir::op(
    "tosa.abs",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct AbsOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
