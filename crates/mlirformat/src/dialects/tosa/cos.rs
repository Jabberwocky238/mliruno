use super::*;

#[mlir::op(
    "tosa.cos",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_FloatTensor>(input1, output))
)]
pub struct CosOp {
    pub input1: ValueId,
    pub output: Ty,
}
