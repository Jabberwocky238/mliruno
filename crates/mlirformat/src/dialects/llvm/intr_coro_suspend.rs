use super::*;

#[mlir::op(
    "llvm.intr.coro.suspend",
    format = "$save `,` $final attr-dict `:` type($res)",
    results(res)
)]
pub struct CoroSuspendOp {
    #[slot(save_ty)]
    pub save: ValueId,
    #[slot(final_ty, name = "final")]
    pub final_: ValueId,
    #[dtype(is = token)]
    pub save_ty: Type<'static>,
    #[dtype(is = i1)]
    pub final_ty: Type<'static>,
    pub res: Type<'static>,
}
