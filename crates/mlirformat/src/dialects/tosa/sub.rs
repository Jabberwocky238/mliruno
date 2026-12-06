use super::*;

#[mlir::op(
    "tosa.sub",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct SubOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
