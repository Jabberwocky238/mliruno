use super::*;

/// Cluster Barrier Relaxed Arrive Op
#[mlir::op(
    "nvvm.cluster.arrive.relaxed",
    format = "attr-dict"
)]
pub struct ClusterArriveRelaxedOp {
    pub aligned: bool,
}
