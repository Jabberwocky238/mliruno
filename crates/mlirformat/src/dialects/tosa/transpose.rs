use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.transpose",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), DenseI32ArrayAttr(perms), TransposePerms(input1, perms, output))
)]
pub struct TransposeOp {
    pub input1: ValueId,
    pub perms: Attr,
    pub output: Ty,
}
