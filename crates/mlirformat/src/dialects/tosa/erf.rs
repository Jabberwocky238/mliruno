use super::*;

#[mlir::op(
    "tosa.erf",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct ErfOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
