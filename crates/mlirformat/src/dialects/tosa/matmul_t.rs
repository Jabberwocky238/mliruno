use super::*;

#[mlir::op(
    "tosa.matmul_t",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct MatmulTOp {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(a_zp_ty)]
    pub a_zp: ValueId,
    #[slot(b_zp_ty)]
    pub b_zp: ValueId,
    pub a_ty: Type<'static>,
    pub b_ty: Type<'static>,
    pub a_zp_ty: Type<'static>,
    pub b_zp_ty: Type<'static>,
    pub output: Type<'static>,
}
