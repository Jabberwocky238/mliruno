use super::*;

/// awaits the async operand and resumes the coroutine
#[mlir::op(
    "async.runtime.await_and_resume",
    format = "$operand `,` $handle attr-dict `:` type($operand)",
    traits(AnyTypeOf<Async_AnyAsyncType>(operand), AnyTypeOf<Async_CoroHandleType>(handle))
)]
pub struct RuntimeAwaitAndResumeOp {
    pub operand: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
}
