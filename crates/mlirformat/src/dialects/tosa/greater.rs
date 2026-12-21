use super::*;

#[mlir::op(
    "tosa.greater",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsElementType, AnyTypeOf<Tosa_Tensor>(input1, input2), AnyTypeOf<Tosa_I1Tensor>(output))
)]
pub struct GreaterOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
