use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.mlir.constant",
    format = "`(` $value `)` attr-dict `:` type($res)",
    traits(Pure, ConstantLike, LLVM_Type(res), Constant(value, res))
)]
pub struct ConstantOp {
    pub value: Attr,
    pub res: Ty,
}

impl crate::ConstantLike for ConstantOp {
    fn value(&self) -> Attr {
        self.value
    }
}
