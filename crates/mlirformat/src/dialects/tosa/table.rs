use super::*;

#[mlir::op(
    "tosa.table",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct TableOp {
    pub input1: ValueId,
    pub table: ValueId,
    pub output: Type<'static>,
}
