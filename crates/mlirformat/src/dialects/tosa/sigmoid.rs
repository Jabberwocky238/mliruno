use super::*;

#[mlir::op(
    "tosa.sigmoid",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor>(input, output))
)]
pub struct SigmoidOp {
    pub input: ValueId,
    pub output: Ty,
}
