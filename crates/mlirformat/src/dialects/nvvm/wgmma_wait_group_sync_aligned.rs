use super::*;

#[mlir::op(
    "nvvm.wgmma.wait.group.sync.aligned",
    format = "attr-dict $group"
)]
pub struct WgmmaWaitGroupSyncOp {
    #[attr(int = "i64")]
    pub group: Attribute<'static>,
}
