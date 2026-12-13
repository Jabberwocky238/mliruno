use super::*;

/// suspends the coroutine
#[mlir::op(
    "async.coro.suspend",
    format = "$state `,` $suspendDest `,` $resumeDest `,` $cleanupDest attr-dict",
    traits(IsTerminator)
)]
pub struct CoroSuspendOp {
    #[dtype(is = "!async.coro.state")]
    pub state: ValueId,
    #[name = "suspendDest"]
    pub suspend_dest: BlockId,
    #[name = "resumeDest"]
    pub resume_dest: BlockId,
    #[name = "cleanupDest"]
    pub cleanup_dest: BlockId,
}
