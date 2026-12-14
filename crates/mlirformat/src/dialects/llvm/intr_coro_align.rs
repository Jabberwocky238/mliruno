use super::*;

#[mlir::op(
    "llvm.intr.coro.align",
    format = "attr-dict `:` type($res)",
    traits(LLVM_Type(res))
)]
pub struct CoroAlignOp {
    pub res: Type<'static>,
}
