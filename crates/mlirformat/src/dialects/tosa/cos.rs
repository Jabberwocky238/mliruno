use super::*;

#[mlir::op(
    "tosa.cos",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct CosOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
