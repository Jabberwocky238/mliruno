use super::*;

#[mlir::op(
    "llvm.intr.coro.free",
    format = "$id `,` $handle attr-dict `:` functional-type($id $handle, $res)"
)]
pub struct CoroFreeOp {
    #[dtype(is = token)]
    pub id: ValueId,
    pub handle: ValueId,
    pub res: Type<'static>,
}
