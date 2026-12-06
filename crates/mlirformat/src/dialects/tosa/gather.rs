use super::*;

#[mlir::op(
    "tosa.gather",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(TosaResolvableShapeOperands)
)]
pub struct GatherOp {
    pub values: ValueId,
    pub indices: ValueId,
    pub output: Type<'static>,
}
