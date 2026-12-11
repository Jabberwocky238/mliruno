use super::*;

#[mlir::op(
    "nvvm.wgmma.fence.aligned",
    format = "attr-dict"
)]
pub struct WgmmaFenceAlignedOp {
}
