#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.resume`: resumes the coroutine on a thread managed by the runtime
///
/// The `async.runtime.resume` operation resumes the coroutine on a thread
/// managed by the runtime.
#[mlir::op("async.runtime.resume", format = "$handle attr-dict")]
pub struct RuntimeResumeOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
}
