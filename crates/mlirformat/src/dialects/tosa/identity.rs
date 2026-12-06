use super::*;

#[mlir::op(
    "tosa.identity",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct IdentityOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'static>,
    pub output: Type<'static>,
}
