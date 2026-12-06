use super::*;

#[mlir::op(
    "tosa.sigmoid",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct SigmoidOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}
