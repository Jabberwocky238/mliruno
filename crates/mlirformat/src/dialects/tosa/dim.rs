use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.dim",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input1), I32Attr(axis), AnyTypeOf<Tosa_Shape>(output), DimAxis(input1, axis, output))
)]
pub struct DimOp {
    pub input1: ValueId,
    pub axis: Attr,
    pub output: Ty,
}
