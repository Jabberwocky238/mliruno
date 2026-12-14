use super::*;

#[mlir::op(
    "tosa.logical_xor",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_I1Tensor>(input1, input2, output))
)]
pub struct LogicalXorOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
