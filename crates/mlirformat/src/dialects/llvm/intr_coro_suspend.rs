use super::*;

#[mlir::op(
    "llvm.intr.coro.suspend",
    format = "$save `,` $final attr-dict `:` type($res)"
)]
pub struct CoroSuspendOp {
    #[dtype(is = token)]
    pub save: ValueId,
    #[name = "final"]
    #[dtype(is = i1)]
    pub final_: ValueId,
    pub res: Type<'static>,
}
