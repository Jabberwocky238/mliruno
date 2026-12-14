use super::*;

/// Returns the value to parent op
#[mlir::op(
    "shape.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, YieldMatchesParent(operands))
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}
