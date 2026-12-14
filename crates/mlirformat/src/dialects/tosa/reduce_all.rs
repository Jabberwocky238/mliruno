use super::*;

#[mlir::op(
    "tosa.reduce_all",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input, output), I32Attr(axis))
)]
pub struct ReduceAllOp {
    pub input: ValueId,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
