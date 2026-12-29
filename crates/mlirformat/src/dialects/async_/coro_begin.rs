use super::*;

/// returns a handle to the coroutine
#[mlir::op(
    "async.coro.begin",
    format = "$id attr-dict",
    traits(AnyTypeOf<Async_CoroIdType>(id), AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct CoroBeginOp {
    #[dtype(is = CoroIdType)]
    pub id: ValueId,
    #[dtype(is = CoroHandleType)]
    pub handle: Ty,
}
