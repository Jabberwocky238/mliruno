use super::*;

#[mlir::op(
    "tosa.div_floor_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks)
)]
pub struct DivFloorShapeOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
