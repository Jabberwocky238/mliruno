use super::*;

#[mlir::op(
    "nvvm.fence.sc.cluster",
    format = "attr-dict"
)]
pub struct FenceScClusterOp {
}
