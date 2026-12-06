use super::*;

#[mlir::op(
    "gpu.yield",
    format = "attr-dict ($values^ `:` type($values))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct YieldOp {
    pub values: Vec<ValueId>,
}
