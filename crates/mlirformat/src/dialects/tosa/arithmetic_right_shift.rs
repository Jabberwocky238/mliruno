use super::*;

#[mlir::op(
    "tosa.arithmetic_right_shift",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, input2, output), BoolAttr(round))
)]
pub struct ArithmeticRightShiftOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub round: Attribute<'static>,
    pub output: Type<'static>,
}
