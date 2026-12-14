use super::*;

#[mlir::op(
    "tosa.pow",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, input2, output))
)]
pub struct PowOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
