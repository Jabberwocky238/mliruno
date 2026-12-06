use super::*;

#[mlir::op(
    "llvm.intr.coro.size",
    format = "attr-dict `:` type($res)",
    results(res)
)]
pub struct CoroSizeOp {
    pub res: Type<'static>,
}
