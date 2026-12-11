use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.commit.group",
    format = "attr-dict"
)]
pub struct CpAsyncBulkCommitGroupOp {
}
