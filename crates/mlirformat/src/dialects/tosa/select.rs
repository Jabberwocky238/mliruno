use super::*;

#[mlir::op(
    "tosa.select",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_I1Tensor>(input1), AnyTypeOf<Tosa_Tensor>(input2, input3, output), SelectTypes(input1, input2, input3, output))
)]
pub struct SelectOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub input3: ValueId,
    pub output: Type<'static>,
}
