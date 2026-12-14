use super::*;

#[mlir::op(
    "tosa.const_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, AnyTypeOf<Tosa_Shape>(output), ConstShape(values, output))
)]
pub struct ConstShapeOp {
    pub values: Attribute<'static>,
    pub output: Type<'static>,
}
