use super::*;

#[mlir::op(
    "tosa.concat",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ConcatOp {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    pub axis: Attribute<'static>,
    pub input1_ty: Vec<Type<'static>>,
    pub output: Type<'static>,
}
