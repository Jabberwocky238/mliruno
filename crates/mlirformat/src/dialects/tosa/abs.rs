use super::*;

#[mlir::op(
    "tosa.abs",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct AbsOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'static>,
    pub output: Type<'static>,
}
