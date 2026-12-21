use super::*;

#[mlir::op(
    "tosa.abs",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor>(input1, output))
)]
pub struct AbsOp {
    pub input1: ValueId,
    pub output: Ty,
}
