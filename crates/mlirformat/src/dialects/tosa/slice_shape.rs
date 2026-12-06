use super::*;

#[mlir::op(
    "tosa.slice_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator)
)]
pub struct SliceShapeOp {
    pub input: ValueId,
    pub start: ValueId,
    pub size: ValueId,
    pub output: Type<'static>,
}
