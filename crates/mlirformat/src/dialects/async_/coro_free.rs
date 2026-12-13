use super::*;

/// deallocates the coroutine frame
#[mlir::op(
    "async.coro.free",
    format = "$id `,` $handle attr-dict"
)]
pub struct CoroFreeOp {
    #[dtype(is = "!async.coro.id")]
    pub id: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
}
