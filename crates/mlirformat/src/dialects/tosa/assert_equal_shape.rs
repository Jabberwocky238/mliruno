use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.assert_equal_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AnyTypeOf<Tosa_Shape>(input1, input2), BoolAttr(allow_broadcast))
)]
pub struct AssertEqualShapeOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub allow_broadcast: Attr,
}
