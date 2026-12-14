use super::*;

#[mlir::op(
    "tosa.reduce_sum",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input, output), I32Attr(axis))
)]
pub struct ReduceSumOp {
    pub input: ValueId,
    pub axis: Attribute<'static>,
    pub output: Type<'static>,
}
