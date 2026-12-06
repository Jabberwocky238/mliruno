use super::*;

#[mlir::op(
    "llvm.intr.coro.begin",
    format = "$token `,` $mem attr-dict `:` functional-type($token $mem, $res)",
    results(res)
)]
pub struct CoroBeginOp {
    #[slot(token_ty)]
    pub token: ValueId,
    #[slot(mem_ty)]
    pub mem: ValueId,
    #[dtype(is = token)]
    pub token_ty: Type<'static>,
    pub mem_ty: Type<'static>,
    pub res: Type<'static>,
}
