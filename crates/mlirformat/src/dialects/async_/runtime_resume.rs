use super::*;

/// resumes the coroutine on a thread managed by the runtime
#[mlir::op(
    "async.runtime.resume",
    format = "$handle attr-dict",
    traits(AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct RuntimeResumeOp {
    #[dtype(is = CoroHandleType)]
    pub handle: ValueId,
}
