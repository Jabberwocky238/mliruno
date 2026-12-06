use super::*;

#[mlir::op(
    "tosa.reduce_all",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ReduceAllOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub axis: Attribute<'static>,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}
