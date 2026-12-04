#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.id`: returns a switched-resume coroutine identifier
///
/// The `async.coro.id` returns a switched-resume coroutine identifier.
#[mlir::op("async.coro.id", format = "attr-dict", results(id))]
pub struct CoroIdOp<'a> {
    #[dtype(is = "!async.coro.id")]
    pub id: Type<'a>,
}
