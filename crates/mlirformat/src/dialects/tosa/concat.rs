use super::*;

#[mlir::op(
    "tosa.concat",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), I32Attr(axis))
)]
pub struct ConcatOp {
    pub input1: Vec<ValueId>,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
