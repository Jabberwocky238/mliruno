use super::*;

#[mlir::op(
    "tosa.mul",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct MulOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub shift: ValueId,
    pub output: Type<'static>,
}
