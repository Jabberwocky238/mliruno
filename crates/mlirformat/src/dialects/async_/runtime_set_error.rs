use super::*;

/// switches token or value to error state
#[mlir::op(
    "async.runtime.set_error",
    format = "$operand attr-dict `:` type($operand)",
    traits(AnyTypeOf<Async_AnyValueOrTokenType>(operand))
)]
pub struct RuntimeSetErrorOp {
    pub operand: ValueId,
}
