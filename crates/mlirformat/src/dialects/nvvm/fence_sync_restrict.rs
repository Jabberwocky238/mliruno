use super::*;

/// Uni-directional thread fence operation
#[mlir::op(
    "nvvm.fence.sync_restrict",
    format = "attr-dict"
)]
pub struct FenceSyncRestrictOp {
    pub order: MemOrderKind,
}
