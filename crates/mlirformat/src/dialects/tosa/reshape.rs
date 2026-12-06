use super::*;

#[mlir::op(
    "tosa.reshape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ReshapeOp {
    pub input1: ValueId,
    pub shape: ValueId,
    pub output: Type<'static>,
}
