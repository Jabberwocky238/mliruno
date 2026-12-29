use super::*;

use mlircontext::Attr;

/// drops a reference to async value
#[mlir::op(
    "async.runtime.drop_ref",
    format = "$operand attr-dict `:` type($operand)",
    traits(AnyTypeOf<Async_AnyAsyncType>(operand))
)]
pub struct RuntimeDropRefOp {
    pub operand: ValueId,
    #[attr(int = "i64")]
    pub count: Attr,
}
