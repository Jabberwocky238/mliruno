use super::*;

#[mlir::op(
    "tosa.exp2_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_Shape>(input, output))
)]
pub struct Exp2ShapeOp {
    pub input: ValueId,
    pub output: Ty,
}
