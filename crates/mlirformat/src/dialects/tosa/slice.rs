use super::*;

#[mlir::op(
    "tosa.slice",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct SliceOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    pub input1_ty: Type<'static>,
    pub start_ty: Type<'static>,
    pub size_ty: Type<'static>,
    pub output: Type<'static>,
}
