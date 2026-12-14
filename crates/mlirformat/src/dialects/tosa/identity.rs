use super::*;

#[mlir::op(
    "tosa.identity",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, output))
)]
pub struct IdentityOp {
    pub input1: ValueId,
    pub output: Type<'static>,
}
