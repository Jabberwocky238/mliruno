use super::*;

#[mlir::op(
    "tosa.select",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct SelectOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: ValueId,
    pub input1_ty: Type<'static>,
    pub input2_ty: Type<'static>,
    pub input3_ty: Type<'static>,
    pub output: Type<'static>,
}
