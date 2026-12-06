use super::*;

#[mlir::op(
    "tosa.reshape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ReshapeOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub input1_ty: Type<'static>,
    pub shape_ty: Type<'static>,
    pub output: Type<'static>,
}
