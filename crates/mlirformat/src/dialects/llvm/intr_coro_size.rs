use super::*;

#[mlir::op(
    "llvm.intr.coro.size",
    format = "attr-dict `:` type($res)",
    traits(LLVM_Type(res))
)]
pub struct CoroSizeOp {
    pub res: Type<'static>,
}
