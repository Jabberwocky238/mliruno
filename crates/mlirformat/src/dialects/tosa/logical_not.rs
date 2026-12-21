use super::*;

#[mlir::op(
    "tosa.logical_not",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_I1Tensor>(input1, output))
)]
pub struct LogicalNotOp {
    pub input1: ValueId,
    pub output: Ty,
}
