use super::*;

#[mlir::op(
    "llvm.intr.coro.align",
    format = "attr-dict `:` type($res)"
)]
pub struct CoroAlignOp {
    pub res: Type<'static>,
}
