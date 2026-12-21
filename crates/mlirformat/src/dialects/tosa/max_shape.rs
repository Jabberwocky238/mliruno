use super::*;

#[mlir::op(
    "tosa.max_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_Shape>(input1, input2, output))
)]
pub struct MaxShapeOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
