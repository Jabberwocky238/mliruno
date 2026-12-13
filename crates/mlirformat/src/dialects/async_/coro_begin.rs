use super::*;

/// returns a handle to the coroutine
#[mlir::op(
    "async.coro.begin",
    format = "$id attr-dict"
)]
pub struct CoroBeginOp {
    #[dtype(is = "!async.coro.id")]
    pub id: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle: Type<'static>,
}
