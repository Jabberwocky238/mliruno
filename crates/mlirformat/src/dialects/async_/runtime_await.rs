use super::*;

/// blocks the caller thread until the operand becomes available
#[mlir::op(
    "async.runtime.await",
    format = "$operand attr-dict `:` type($operand)"
)]
pub struct RuntimeAwaitOp {
    pub operand: ValueId,
}
