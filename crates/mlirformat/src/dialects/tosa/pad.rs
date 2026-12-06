use super::*;

#[mlir::op(
    "tosa.pad",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct PadOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(pad_const_ty)]
    pub pad_const: ValueId,
    pub input1_ty: Type<'static>,
    pub padding_ty: Type<'static>,
    pub pad_const_ty: Type<'static>,
    pub output: Type<'static>,
}
