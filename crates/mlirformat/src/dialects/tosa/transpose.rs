use super::*;

#[mlir::op(
    "tosa.transpose",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct TransposeOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub perms: Attribute<'static>,
    pub input1_ty: Type<'static>,
    pub output: Type<'static>,
}
