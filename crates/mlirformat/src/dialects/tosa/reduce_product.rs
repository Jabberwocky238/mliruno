use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.reduce_product",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, AnyTypeOf<Tosa_TensorAtLeast1D>(input, output), I32Attr(axis), ReduceAxis(input, axis, output))
)]
pub struct ReduceProductOp {
    pub input: ValueId,
    pub axis: Attr,
    pub output: Ty,
}
