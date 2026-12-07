use super::*;

#[mlir::op(
    "tosa.add",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct AddOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
