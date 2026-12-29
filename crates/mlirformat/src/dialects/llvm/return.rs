use super::*;

#[mlir::op(
    "llvm.return",
    format = "attr-dict ($arg^ `:` type($arg))?",
    traits(Pure, IsTerminator, ReturnLike, LLVM_Type(arg)),
    verify(Return(arg))
)]
pub struct ReturnOp {
    pub arg: Vec<ValueId>,
}
