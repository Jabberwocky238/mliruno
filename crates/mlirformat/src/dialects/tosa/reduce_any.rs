use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.reduce_any",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input, output), I32Attr(axis), ReduceAxis(input, axis, output))
)]
pub struct ReduceAnyOp {
    pub input: ValueId,
    pub axis: Attr,
    pub output: Ty,
}
