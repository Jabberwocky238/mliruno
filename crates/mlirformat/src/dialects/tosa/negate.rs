use super::*;

#[mlir::op(
    "tosa.negate",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct NegateOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input1_zp_ty)]
    pub input1_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub input1_ty: Type<'static>,
    pub input1_zp_ty: Type<'static>,
    pub output_zp_ty: Type<'static>,
    pub output: Type<'static>,
}
