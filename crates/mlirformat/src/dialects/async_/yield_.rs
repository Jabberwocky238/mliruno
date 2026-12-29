use super::*;

/// terminator for Async execute operation
#[mlir::op(
    "async.yield",
    format = "($operands^ `:` type($operands))? attr-dict",
    traits(Pure, IsTerminator, ReturnLike),
    verify(HasParent(ExecuteOp))
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}
