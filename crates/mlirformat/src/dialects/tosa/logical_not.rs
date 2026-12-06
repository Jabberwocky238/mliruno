use super::*;

#[mlir::op(
    "tosa.logical_not",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct LogicalNotOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'static>,
    pub output: Type<'static>,
}
