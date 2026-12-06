use super::*;

#[mlir::op(
    "llvm.intr.coro.free",
    format = "$id `,` $handle attr-dict `:` functional-type($id $handle, $res)",
    results(res)
)]
pub struct CoroFreeOp {
    #[slot(id_ty)]
    pub id: ValueId,
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = token)]
    pub id_ty: Type<'static>,
    pub handle_ty: Type<'static>,
    pub res: Type<'static>,
}
