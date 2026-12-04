#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.await_and_resume`: awaits the async operand and resumes the coroutine
///
/// The `async.runtime.await_and_resume` operation awaits for the operand to
/// become available or error and resumes the coroutine on a thread managed by
/// the runtime.
#[mlir::op("async.runtime.await_and_resume", format = "$operand `,` $handle attr-dict `:` type($operand)")]
pub struct RuntimeAwaitAndResumeOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
}
