use super::*;

/// Cluster Barrier Wait Op
#[mlir::op(
    "nvvm.cluster.wait",
    format = "attr-dict"
)]
pub struct ClusterWaitOp {
    pub aligned: bool,
}
