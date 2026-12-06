use super::*;

#[mlir::op(
    "tosa.const_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator)
)]
pub struct ConstShapeOp {
    pub values: Attribute<'static>,
    pub output: Type<'static>,
}
