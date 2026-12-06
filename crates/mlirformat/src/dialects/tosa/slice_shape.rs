use super::*;

#[mlir::op(
    "tosa.slice_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator)
)]
pub struct SliceShapeOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    pub input_ty: Type<'static>,
    pub start_ty: Type<'static>,
    pub size_ty: Type<'static>,
    pub output: Type<'static>,
}
