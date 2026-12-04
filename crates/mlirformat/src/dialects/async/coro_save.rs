#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.coro.save`: saves the coroutine state
///
/// The `async.coro.saves` saves the coroutine state.
#[mlir::op("async.coro.save", format = "$handle attr-dict", results(state))]
pub struct CoroSaveOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.handle")]
    pub handle_ty: Type<'a>,
    #[dtype(is = "!async.coro.state")]
    pub state: Type<'a>,
}
