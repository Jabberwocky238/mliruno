use super::*;

/// creates an async runtime token or value
#[mlir::op(
    "async.runtime.create",
    format = "attr-dict `:` type($result)",
    traits(AnyTypeOf<Async_AnyValueOrTokenType>(result))
)]
pub struct RuntimeCreateOp {
    pub result: Type<'static>,
}
