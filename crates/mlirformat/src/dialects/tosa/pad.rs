use super::*;

#[mlir::op(
    "tosa.pad",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), AnyTypeOf<Tosa_Shape>(padding), AnyTypeOf<Tosa_ScalarTensor>(pad_const), PadShape(input1, padding, pad_const, output))
)]
pub struct PadOp {
    pub input1: ValueId,
    pub padding: ValueId,
    pub pad_const: ValueId,
    pub output: Type<'static>,
}
