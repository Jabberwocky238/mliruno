use super::*;

#[mlir::op(
    "rocdl.sched.barrier",
    format = "$mask attr-dict"
)]
pub struct SchedBarrierOp {
    pub mask: SchedGroupMask,
}
