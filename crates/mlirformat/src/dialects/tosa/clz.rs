use super::*;

#[mlir::op(
    "tosa.clz",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, output))
)]
pub struct ClzOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
