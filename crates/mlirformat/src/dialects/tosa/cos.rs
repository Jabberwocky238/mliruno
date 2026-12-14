use super::*;

#[mlir::op(
    "tosa.cos",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_FloatTensor>(input1, output))
)]
pub struct CosOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
