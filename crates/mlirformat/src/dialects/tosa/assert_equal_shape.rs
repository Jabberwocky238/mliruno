use super::*;

#[mlir::op(
    "tosa.assert_equal_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks)
)]
pub struct AssertEqualShapeOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub allow_broadcast: Attribute<'static>,
    pub input1_ty: Type<'static>,
    pub input2_ty: Type<'static>,
}
