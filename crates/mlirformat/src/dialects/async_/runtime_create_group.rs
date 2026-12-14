use super::*;

/// creates an async runtime group
#[mlir::op(
    "async.runtime.create_group",
    format = "$size `:` type($result) attr-dict",
    traits(Index(size), AnyTypeOf<Async_GroupType>(result))
)]
pub struct RuntimeCreateGroupOp {
    #[dtype(is = index)]
    pub size: ValueId,
    #[dtype(stripped = "!async.group")]
    pub result: Type<'static>,
}
