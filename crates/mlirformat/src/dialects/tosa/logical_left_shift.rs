use super::*;

#[mlir::op(
    "tosa.logical_left_shift",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct LogicalLeftShiftOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
