use super::*;

/// returns a handle to the coroutine
#[mlir::op(
    "async.coro.begin",
    format = "$id attr-dict",
    traits(AnyTypeOf<Async_CoroIdType>(id), AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct CoroBeginOp {
    #[dtype(is = "!async.coro.id")]
    pub id: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle: Type<'static>,
}
