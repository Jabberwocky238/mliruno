use super::*;

#[mlir::op(
    "tosa.matmul_t",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor3D>(a, b, output), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(a_zp, b_zp))
)]
pub struct MatmulTOp {
    pub a: ValueId,
    pub b: ValueId,
    pub a_zp: ValueId,
    pub b_zp: ValueId,
    pub output: Type<'static>,
}
