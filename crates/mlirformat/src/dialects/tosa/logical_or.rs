use super::*;

#[mlir::op(
    "tosa.logical_or",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, IsCommutative, SameOperandsAndResultElementType, AnyTypeOf<Tosa_I1Tensor>(input1, input2, output))
)]
pub struct LogicalOrOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
