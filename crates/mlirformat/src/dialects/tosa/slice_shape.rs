use super::*;

#[mlir::op(
    "tosa.slice_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, AnyTypeOf<Tosa_Shape>(input, output), AnyTypeOf<Tosa_ScalarInt32Tensor>(start, size))
)]
pub struct SliceShapeOp {
    pub input: ValueId,
    pub start: ValueId,
    pub size: ValueId,
    pub output: Type<'static>,
}
