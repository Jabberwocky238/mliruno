use super::*;

/// returns a switched-resume coroutine identifier
#[mlir::op(
    "async.coro.id",
    format = "attr-dict",
    traits(AnyTypeOf<Async_CoroIdType>(id))
)]
pub struct CoroIdOp {
    #[dtype(is = CoroIdType)]
    pub id: Ty,
}
