use super::*;

/// Yield operation
#[mlir::op(
    "shape.assuming_yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, HasParent(AssumingOp))
)]
pub struct AssumingYieldOp {
    pub operands: Vec<ValueId>,
}
