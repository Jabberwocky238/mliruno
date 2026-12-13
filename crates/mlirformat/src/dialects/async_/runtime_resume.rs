use super::*;

/// resumes the coroutine on a thread managed by the runtime
#[mlir::op(
    "async.runtime.resume",
    format = "$handle attr-dict"
)]
pub struct RuntimeResumeOp {
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
}
