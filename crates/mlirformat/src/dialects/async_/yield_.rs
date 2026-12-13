use super::*;

/// terminator for Async execute operation
#[mlir::op(
    "async.yield",
    format = "($operands^ `:` type($operands))? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}
