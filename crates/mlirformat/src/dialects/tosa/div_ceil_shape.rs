use super::*;

#[mlir::op(
    "tosa.div_ceil_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks)
)]
pub struct DivCeilShapeOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'static>,
    pub input2_ty: Type<'static>,
    pub output: Type<'static>,
}
