use super::*;

#[mlir::op(
    "tosa.floor",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor>(input1, output))
)]
pub struct FloorOp {
    pub input1: ValueId,
    pub output: Ty,
}
