use super::*;

/// creates an async runtime group
#[mlir::op(
    "async.runtime.create_group",
    format = "$size `:` type($result) attr-dict"
)]
pub struct RuntimeCreateGroupOp {
    #[dtype(is = index)]
    pub size: ValueId,
    #[dtype(stripped = "!async.group")]
    pub result: Type<'static>,
}
