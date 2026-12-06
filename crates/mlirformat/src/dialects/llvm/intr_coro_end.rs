use super::*;

#[mlir::op(
    "llvm.intr.coro.end",
    format = "$handle `,` $unwind `,` $retvals attr-dict `:` functional-type($handle $unwind $retvals, $res)",
    results(res)
)]
pub struct CoroEndOp {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[slot(unwind_ty)]
    pub unwind: ValueId,
    #[slot(retvals_ty)]
    pub retvals: ValueId,
    pub handle_ty: Type<'static>,
    #[dtype(is = i1)]
    pub unwind_ty: Type<'static>,
    #[dtype(is = token)]
    pub retvals_ty: Type<'static>,
    pub res: Type<'static>,
}
