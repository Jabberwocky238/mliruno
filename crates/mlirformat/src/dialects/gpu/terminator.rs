use super::*;

#[mlir::op(
    "gpu.terminator",
    format = "attr-dict",
    traits(Pure, IsTerminator),
    verify(HasParent(LaunchOp))
)]
pub struct TerminatorOp {
}
