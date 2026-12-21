use super::*;

#[mlir::op(
    "tosa.logical_xor",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, IsCommutative, SameOperandsAndResultElementType, AnyTypeOf<Tosa_I1Tensor>(input1, input2, output))
)]
pub struct LogicalXorOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
