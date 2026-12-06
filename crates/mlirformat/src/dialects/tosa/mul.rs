use super::*;

#[mlir::op(
    "tosa.mul",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct MulOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    pub input1_ty: Type<'static>,
    pub input2_ty: Type<'static>,
    pub shift_ty: Type<'static>,
    pub output: Type<'static>,
}
