use super::*;

#[mlir::op(
    "tosa.sub_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_Shape>(input1, input2, output))
)]
pub struct SubShapeOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
