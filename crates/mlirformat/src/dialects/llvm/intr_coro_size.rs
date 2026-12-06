use super::*;

#[mlir::op(
    "llvm.intr.coro.size",
    format = "attr-dict `:` type($res)"
)]
pub struct CoroSizeOp {
    pub res: Type<'static>,
}
