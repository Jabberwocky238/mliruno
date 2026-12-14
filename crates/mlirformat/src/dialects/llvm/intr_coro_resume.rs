use super::*;

#[mlir::op(
    "llvm.intr.coro.resume",
    format = "$handle attr-dict `:` qualified(type($handle))",
    traits(LLVM_AnyPointer(handle))
)]
pub struct CoroResumeOp {
    pub handle: ValueId,
}
