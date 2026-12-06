use super::*;

#[mlir::op(
    "llvm.intr.coro.resume",
    format = "$handle attr-dict `:` qualified(type($handle))"
)]
pub struct CoroResumeOp {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'static>,
}
