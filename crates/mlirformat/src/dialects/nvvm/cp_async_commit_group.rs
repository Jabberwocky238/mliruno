use super::*;

#[mlir::op(
    "nvvm.cp.async.commit.group",
    format = "attr-dict"
)]
pub struct CpAsyncCommitGroupOp {
}
