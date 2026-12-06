use super::*;

#[mlir::op(
    "gpu.terminator",
    format = "attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator)
)]
pub struct TerminatorOp {
}
