#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.free`: deallocates the coroutine frame
///
/// The `async.coro.free` deallocates the coroutine frame created by the
/// async.coro.begin operation.
#[mlir::op("async.coro.free", format = "$id `,` $handle attr-dict")]
pub struct CoroFreeOp<'a> {
    #[slot(id_ty)]
    pub id: ValueId,
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.id")]
    pub id_ty: Type<'a>,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
}
