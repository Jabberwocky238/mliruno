use super::*;

#[mlir::op(
    "tosa.tanh",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor>(input, output))
)]
pub struct TanhOp {
    pub input: ValueId,
    pub output: Ty,
}
