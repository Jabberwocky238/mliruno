use super::*;

/// returns a switched-resume coroutine identifier
#[mlir::op(
    "async.coro.id",
    format = "attr-dict"
)]
pub struct CoroIdOp {
    #[dtype(is = "!async.coro.id")]
    pub id: Type<'static>,
}
