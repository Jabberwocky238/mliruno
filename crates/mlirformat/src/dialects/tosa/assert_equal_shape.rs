use super::*;

#[mlir::op(
    "tosa.assert_equal_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks)
)]
pub struct AssertEqualShapeOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub allow_broadcast: Attribute<'static>,
}
