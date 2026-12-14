use super::*;

#[mlir::op(
    "tosa.reverse",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), I32Attr(axis), ReverseAxis(input1, axis))
)]
pub struct ReverseOp {
    pub input1: ValueId,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
