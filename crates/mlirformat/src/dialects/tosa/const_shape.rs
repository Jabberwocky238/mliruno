use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.const_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, ConstantLike, AnyTypeOf<Tosa_Shape>(output), ConstShape(values, output))
)]
pub struct ConstShapeOp {
    pub values: Attr,
    pub output: Ty,
}
