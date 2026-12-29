use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.reverse",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), I32Attr(axis), ReverseAxis(input1, axis))
)]
pub struct ReverseOp {
    pub input1: ValueId,
    pub axis: Attr,
    pub output: Ty,
}
