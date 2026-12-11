use super::*;

/// Cluster Barrier Arrive Op
#[mlir::op(
    "nvvm.cluster.arrive",
    format = "attr-dict"
)]
pub struct ClusterArriveOp {
    pub aligned: bool,
}
