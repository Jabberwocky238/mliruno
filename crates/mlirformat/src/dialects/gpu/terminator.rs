use super::*;

#[mlir::op(
    "gpu.terminator",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
)]
pub struct TerminatorOp {
}
