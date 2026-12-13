use super::*;

/// marks the end of the coroutine in the suspend block
#[mlir::op(
    "async.coro.end",
    format = "$handle attr-dict"
)]
pub struct CoroEndOp {
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
}
