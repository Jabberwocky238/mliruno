use super::*;

#[mlir::op(
    "tosa.identity",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct IdentityOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
