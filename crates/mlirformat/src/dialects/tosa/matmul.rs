use super::*;

#[mlir::op(
    "tosa.matmul",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct MatmulOp {
    pub a: ValueId,
    pub b: ValueId,
    pub a_zp: ValueId,
    pub b_zp: ValueId,
    pub output: Type<'static>,
}
