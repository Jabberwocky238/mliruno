use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.concat",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), I32Attr(axis))
)]
pub struct ConcatOp {
    pub input1: Vec<ValueId>,
    pub axis: Attr,
    pub output: Ty,
}
