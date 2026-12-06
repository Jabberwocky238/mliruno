use super::*;

#[mlir::op(
    "tosa.log2_ceil_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks)
)]
pub struct Log2CeilShapeOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
