use super::*;

/// saves the coroutine state
#[mlir::op(
    "async.coro.save",
    format = "$handle attr-dict",
    traits(AnyTypeOf<Async_CoroHandleType>(handle), AnyTypeOf<Async_CoroStateType>(state))
)]
pub struct CoroSaveOp {
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.state")]
    pub state: Type<'static>,
}
