use super::*;

/// marks the end of the coroutine in the suspend block
#[mlir::op(
    "async.coro.end",
    format = "$handle attr-dict",
    traits(AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct CoroEndOp {
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
}
