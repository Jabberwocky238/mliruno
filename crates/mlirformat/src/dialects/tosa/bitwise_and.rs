use super::*;

#[mlir::op(
    "tosa.bitwise_and",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, IsCommutative, SameOperandsAndResultElementType, AnyTypeOf<Tosa_Tensor>(input1, input2, output))
)]
pub struct BitwiseAndOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
