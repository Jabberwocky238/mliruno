use super::*;

#[mlir::op(
    "tosa.sin",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_FloatTensor>(input1, output))
)]
pub struct SinOp {
    pub input1: ValueId,
    pub output: Ty,
}
