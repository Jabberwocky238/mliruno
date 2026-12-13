use super::*;

/// saves the coroutine state
#[mlir::op(
    "async.coro.save",
    format = "$handle attr-dict"
)]
pub struct CoroSaveOp {
    #[dtype(is = "!async.coro.handle")]
    pub handle: ValueId,
    #[dtype(is = "!async.coro.state")]
    pub state: Type<'static>,
}
