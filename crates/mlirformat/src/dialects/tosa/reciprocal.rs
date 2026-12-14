use super::*;

#[mlir::op(
    "tosa.reciprocal",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, output))
)]
pub struct ReciprocalOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
