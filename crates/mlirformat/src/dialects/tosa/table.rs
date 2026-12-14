use super::*;

#[mlir::op(
    "tosa.table",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, output), AnyTypeOf<Tosa_Tensor1D>(table), TableShape(input1, output))
)]
pub struct TableOp {
    pub input1: ValueId,
    pub table: ValueId,
    pub output: Type<'static>,
}
