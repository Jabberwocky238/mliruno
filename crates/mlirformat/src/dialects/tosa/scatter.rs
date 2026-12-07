use super::*;

#[mlir::op(
    "tosa.scatter",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ScatterOp {
    pub values_in: ValueId,
    pub indices: ValueId,
    pub input: ValueId,
    pub values_out: Type<'static>,
}
