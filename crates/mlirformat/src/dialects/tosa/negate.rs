use super::*;

#[mlir::op(
    "tosa.negate",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct NegateOp {
    pub input1: ValueId,
    pub input1_zp: ValueId,
    pub output_zp: ValueId,
    pub output: Type<'static>,
}
