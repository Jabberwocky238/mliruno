use super::*;

#[mlir::op(
    "tosa.equal",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, SameOperandsElementType, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, input2), AnyTypeOf<Tosa_I1Tensor>(output))
)]
pub struct EqualOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Type<'static>,
}
