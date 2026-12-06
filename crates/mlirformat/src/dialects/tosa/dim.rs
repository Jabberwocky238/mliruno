use super::*;

#[mlir::op(
    "tosa.dim",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator)
)]
pub struct DimOp {
    pub input1: ValueId,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
