use super::*;

#[mlir::op(
    "tosa.concat",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ConcatOp {
    pub input1: Vec<ValueId>,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
