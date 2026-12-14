use super::*;

#[mlir::op(
    "gpu.terminator",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, HasParent(LaunchOp))
)]
pub struct TerminatorOp {
}
