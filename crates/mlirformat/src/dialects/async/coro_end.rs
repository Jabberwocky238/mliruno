#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.end`: marks the end of the coroutine in the suspend block
///
/// The `async.coro.end` marks the point where a coroutine needs to return
/// control back to the caller if it is not an initial invocation of the
/// coroutine. In the start part of the coroutine it is no-op.
#[mlir::op("async.coro.end", format = "$handle attr-dict")]
pub struct CoroEndOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
}
