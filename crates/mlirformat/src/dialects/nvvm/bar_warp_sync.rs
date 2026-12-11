use super::*;

/// Warp Barrier Synchronization Op
#[mlir::op(
    "nvvm.bar.warp.sync",
    format = "$mask attr-dict `:` type($mask)"
)]
pub struct SyncWarpOp {
    pub mask: ValueId,
}
