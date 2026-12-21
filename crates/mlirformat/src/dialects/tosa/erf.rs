use super::*;

#[mlir::op(
    "tosa.erf",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor>(input, output))
)]
pub struct ErfOp {
    pub input: ValueId,
    pub output: Ty,
}
