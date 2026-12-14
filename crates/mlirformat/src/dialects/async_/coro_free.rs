use super::*;

/// deallocates the coroutine frame
#[mlir::op(
    "async.coro.free",
    format = "$id `,` $handle attr-dict",
    traits(AnyTypeOf<Async_CoroIdType>(id), AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct CoroFreeOp {
    #[dtype(is = "!async.coro.id")]
    pub id: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
}
