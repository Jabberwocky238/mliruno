use super::*;

#[mlir::op(
    "tosa.arithmetic_right_shift",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct ArithmeticRightShiftOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub round: Attribute<'static>,
    pub input1_ty: Type<'static>,
    pub input2_ty: Type<'static>,
    pub output: Type<'static>,
}
