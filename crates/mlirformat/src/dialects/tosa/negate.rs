use super::*;

#[mlir::op(
    "tosa.negate",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, output), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input1_zp, output_zp), NegateOperands(input1, input1_zp, output_zp, output))
)]
pub struct NegateOp {
    pub input1: ValueId,
    pub input1_zp: ValueId,
    pub output_zp: ValueId,
    pub output: Type<'static>,
}
