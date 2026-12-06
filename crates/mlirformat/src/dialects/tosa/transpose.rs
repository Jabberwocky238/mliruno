use super::*;

#[mlir::op(
    "tosa.transpose",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct TransposeOp {
    pub input1: ValueId,
    pub perms: Attribute<'static>,
    pub output: Type<'static>,
}
