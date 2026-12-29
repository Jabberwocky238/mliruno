use super::*;

/// deallocates the coroutine frame
#[mlir::op(
    "async.coro.free",
    format = "$id `,` $handle attr-dict",
    traits(AnyTypeOf<Async_CoroIdType>(id), AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct CoroFreeOp {
    #[dtype(is = CoroIdType)]
    pub id: ValueId,
    #[dtype(is = CoroHandleType)]
    pub handle: ValueId,
}
