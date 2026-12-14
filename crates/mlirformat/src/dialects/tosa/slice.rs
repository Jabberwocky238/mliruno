use super::*;

#[mlir::op(
    "tosa.slice",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), AnyTypeOf<Tosa_Shape>(start, size))
)]
pub struct SliceOp {
    pub input1: ValueId,
    pub start: ValueId,
    pub size: ValueId,
    pub output: Type<'static>,
}
