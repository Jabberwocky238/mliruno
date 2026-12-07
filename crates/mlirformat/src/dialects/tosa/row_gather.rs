use super::*;

#[mlir::op(
    "tosa.row_gather",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct RowGatherOp {
    pub values: ValueId,
    pub indices: ValueId,
    pub row_count: ValueId,
    pub output: Type<'static>,
}
