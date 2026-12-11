use super::*;

#[mlir::op(
    "nvvm.wgmma.commit.group.sync.aligned",
    format = "attr-dict"
)]
pub struct WgmmaGroupSyncAlignedOp {
}
