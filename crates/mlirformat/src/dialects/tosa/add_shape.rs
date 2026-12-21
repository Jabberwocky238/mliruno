use super::*;

#[mlir::op(
    "tosa.add_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_Shape>(input1, input2, output))
)]
pub struct AddShapeOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
