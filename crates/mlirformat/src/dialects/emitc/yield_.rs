use super::*;

/// Block termination operation
#[mlir::op(
    "emitc.yield",
    format = "attr-dict ($result^ `:` type($result))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct YieldOp {
    pub result: Option<ValueId>,
}
