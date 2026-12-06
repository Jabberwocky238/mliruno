use super::*;

#[mlir::op(
    "vector.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    pub operands: Vec<ValueId>,
}
