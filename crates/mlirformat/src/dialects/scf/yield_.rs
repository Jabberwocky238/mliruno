use super::*;

#[mlir::op(
    "scf.yield",
    format = "attr-dict ($results^ `:` type($results))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, HasParent(ExecuteRegion, For, If, IndexSwitch, While))
)]
pub struct YieldOp {
    pub results: Vec<ValueId>,
}
