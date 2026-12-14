use super::*;

#[mlir::op(
    "tosa.logical_not",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_I1Tensor>(input1, output))
)]
pub struct LogicalNotOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
