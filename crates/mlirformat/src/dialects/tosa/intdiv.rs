use super::*;

#[mlir::op(
    "tosa.intdiv",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Int32Or64Tensor>(input1, input2, output))
)]
pub struct IntdivOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
