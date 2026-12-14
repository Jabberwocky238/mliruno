use super::*;

/// Warp Barrier Synchronization Op
#[mlir::op(
    "nvvm.bar.warp.sync",
    format = "$mask attr-dict `:` type($mask)",
    traits(I32(mask))
)]
pub struct SyncWarpOp {
    pub mask: ValueId,
}
