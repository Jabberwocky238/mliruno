use super::*;

#[mlir::op(
    "tosa.mul",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, input2, output), AnyTypeOf<Tosa_ScalarInt8Tensor>(shift))
)]
pub struct MulOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub shift: ValueId,
    pub output: Type<'static>,
}
