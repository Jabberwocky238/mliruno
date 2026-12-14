use super::*;

/// switches token or value to available state
#[mlir::op(
    "async.runtime.set_available",
    format = "$operand attr-dict `:` type($operand)",
    traits(AnyTypeOf<Async_AnyValueOrTokenType>(operand))
)]
pub struct RuntimeSetAvailableOp {
    pub operand: ValueId,
}
