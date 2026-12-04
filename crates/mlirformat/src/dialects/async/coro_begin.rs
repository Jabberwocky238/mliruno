#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.begin`: returns a handle to the coroutine
///
/// The `async.coro.begin` allocates a coroutine frame and returns a handle to
/// the coroutine.
#[mlir::op("async.coro.begin", format = "$id attr-dict", results(handle))]
pub struct CoroBeginOp<'a> {
    #[slot(id_ty)]
    pub id: ValueId,
    #[dtype(is = "!async.coro.id")]
    pub id_ty: Type<'a>,
    #[dtype(is = "!async.coro.handle")]
    pub handle: Type<'a>,
}
