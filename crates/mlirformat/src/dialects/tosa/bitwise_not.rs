use super::*;

#[mlir::op(
    "tosa.bitwise_not",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct BitwiseNotOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'static>,
    pub output: Type<'static>,
}
